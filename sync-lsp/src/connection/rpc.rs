use log::{warn, Level};
use serde::Serialize;
use serde_json::{to_value, Map, Value};

use crate::lifecycle::initialize::ClientCapabilities;
use crate::window::MessageType;
use crate::{Connection, TypeProvider, Server};
use super::jsonrpc::{RpcConnection, Callback, RpcError, MessageID, RpcResolver};

pub(crate) trait EndpointOptions: Clone + Default + Serialize {
    const METHOD: &'static str;
    const ANNOUNCEMENT: Announcement = Announcement::Static;
    const REQUIREMENT: Requirement = Requirement::None;

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>>;

    fn supported(_: &ClientCapabilities) -> bool {
        true
    }

    fn dynamic_registration(_: &ClientCapabilities) -> bool {
        false
    }
}

pub(crate) enum Announcement {
    Static,
    Dynamic,
    Never
}

pub(crate) enum Requirement {
    None,
    Setter(&'static str),
    Commands
}

pub(crate) struct Endpoint<T: TypeProvider, O: EndpointOptions> {
    callback: Callback<Server<T>>,
    options: Option<O>,
    registration: Registration
}

#[derive(Clone, Copy, PartialEq)]
enum Registration {
    Implicit,
    Unregistered,
    Pending,
    Static,
    Dynamic(u32)
}

impl<T: TypeProvider> RpcResolver for Server<T> {
    type Connection = Connection<T>;

    fn connection(&mut self) -> &mut Self::Connection {
        &mut self.connection
    }

    fn resolve(&self, method: &str) -> Option<Callback<Self>> {
        self.lifecycle.resolve(method)
            .or(self.window.resolve(method))
            .or(self.text_document.resolve(method))
            .or(self.workspace.resolve(method))
    }

    fn idle(&mut self) {
        let Some(callback) = self.idle else { return };
        if !self.connection.running || self.connection.transport.waiting() { return }

        self.connection.idle = true;
        callback(self);
        self.connection.idle = false;
    }
}

impl<T: TypeProvider> RpcConnection for Connection<T> {
    fn transport(&mut self) -> &mut crate::Transport {
        &mut self.transport
    }

    fn take_error(&mut self) -> Option<RpcError> {
        self.error.take()
    }

    fn exited(&self) -> bool {
        self.exited
    }

    fn accepts(&self, method: &str) -> bool {
        self.initialized || matches!(method, "initialize" | "exit")
    }

    fn next_request(&mut self) -> u64 {
        self.last_request = self.last_request.wrapping_add(1);
        self.last_request
    }

    fn log(&mut self, level: Level, message: String) {
        let r#type = match level {
            Level::Error => MessageType::Error,
            Level::Warn => MessageType::Warning,
            Level::Info => MessageType::Info,
            Level::Debug => MessageType::Log,
            Level::Trace => MessageType::Log
        };

        self.log_message(r#type, message)
    }

    fn set_current_request(&mut self, id: Option<MessageID>) {
        self.current_request = id;
    }
}

impl<T: TypeProvider, O: EndpointOptions> Endpoint<T, O> {
    pub(crate) fn new() -> Self {
        Self::with_options(match O::REQUIREMENT {
            Requirement::None => Some(O::default()),
            Requirement::Setter(_) | Requirement::Commands => None
        })
    }

    pub(crate) fn with_options(options: Option<O>) -> Self {
        Endpoint {
            callback: O::default_callback(),
            options,
            registration: Registration::Unregistered
        }
    }

    pub(crate) fn enabled(&self) -> bool {
        self.registration != Registration::Unregistered
    }

    pub(super) fn announce(&mut self, capabilities: &ClientCapabilities) -> Option<O> {
        if self.registration != Registration::Static { return None }

        if !O::supported(capabilities) {
            self.registration = Registration::Unregistered;
            Self::warn_unsupported();
            return None
        }

        if self.options.is_none() {
            self.registration = Registration::Unregistered;
            Self::warn_missing_options();
        }

        self.options.clone()
    }

    pub(super) fn register_static(&mut self) {
        self.registration = Registration::Static;
    }

    pub(super) fn register_pending(&mut self, connection: &mut Connection<T>) {
        if self.registration == Registration::Pending {
            self.register(connection);
        }
    }

    pub(crate) fn set_options(&mut self, connection: &mut Connection<T>, options: O) {
        let previous = self.register_options();
        self.options = Some(options);
        self.refresh(connection, previous);
    }

    pub(crate) fn update_options(&mut self, connection: &mut Connection<T>, update: impl FnOnce(&mut O)) {
        let previous = self.register_options();
        self.options.as_mut().map(update);
        self.refresh(connection, previous);
    }

    fn refresh(&mut self, connection: &mut Connection<T>, previous: Option<Value>) {
        if !connection.initialized || self.register_options() == previous { return }

        self.clear_rejected(connection);
        match self.registration {
            Registration::Dynamic(id) => {
                self.register(connection);
                connection.unregister(id, O::METHOD);
            },
            Registration::Static => warn!("The options of {} can't be changed after initialization", O::METHOD),
            Registration::Implicit | Registration::Unregistered | Registration::Pending => ()
        }
    }

    pub(crate) fn set_callback(&mut self, connection: &mut Connection<T>, callback: Option<Callback<Server<T>>>) {
        let enabled = callback.is_some();
        self.callback = callback.unwrap_or_else(O::default_callback);

        self.clear_rejected(connection);
        match self.registration {
            _ if !enabled && !connection.initialized => self.registration = Registration::Unregistered,
            _ if !connection.initialized => self.registration = match O::ANNOUNCEMENT {
                Announcement::Static => Registration::Static,
                Announcement::Dynamic => Registration::Pending,
                Announcement::Never => Registration::Implicit
            },
            Registration::Implicit if !enabled => self.registration = Registration::Unregistered,
            Registration::Unregistered if enabled => self.register(connection),
            Registration::Pending if !enabled => self.registration = Registration::Unregistered,
            Registration::Static if !enabled => warn!("{} can't be unregistered, since it was registered during initialization", O::METHOD),
            Registration::Dynamic(id) if !enabled => {
                self.registration = Registration::Unregistered;
                connection.unregister(id, O::METHOD);
            },
            _ => ()
        }
    }

    pub(crate) fn callback(&self) -> Callback<Server<T>> {
        self.callback.clone()
    }

    fn register(&mut self, connection: &mut Connection<T>) {
        self.registration = Registration::Unregistered;

        if let Announcement::Never = O::ANNOUNCEMENT {
            self.registration = Registration::Implicit;
            return
        }

        if !O::supported(&connection.capabilities) {
            return Self::warn_unsupported()
        }

        let Some(options) = self.register_options() else {
            return Self::warn_missing_options()
        };

        if !O::dynamic_registration(&connection.capabilities) {
            return warn!("The client doesn't support dynamic registration of {}", O::METHOD)
        }

        if let Some(id) = connection.register(O::METHOD, options) {
            self.registration = Registration::Dynamic(id);
        }
    }

    fn clear_rejected(&mut self, connection: &mut Connection<T>) {
        if let Registration::Dynamic(id) = self.registration {
            if connection.rejected_registrations.remove(&id) {
                self.registration = Registration::Unregistered;
            }
        }
    }

    fn warn_unsupported() {
        warn!("The client doesn't support {}", O::METHOD);
    }

    fn warn_missing_options() {
        match O::REQUIREMENT {
            Requirement::None => (),
            Requirement::Setter(setter) => warn!("{} can't be registered before calling {setter}", O::METHOD),
            Requirement::Commands => warn!("{} can't be registered, because TypeProvider::Command has no commands", O::METHOD)
        }
    }

    fn register_options(&self) -> Option<Value> {
        let mut options = match to_value(self.options.as_ref()?) {
            Ok(Value::Object(options)) => options,
            _ => Map::new()
        };

        if O::METHOD.starts_with("textDocument/") {
            options.insert("documentSelector".to_string(), Value::Null);
        }

        Some(Value::Object(options))
    }
}
