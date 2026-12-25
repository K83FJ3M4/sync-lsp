use log::{warn, Level};

use crate::window::MessageType;
use crate::{Connection, TypeProvider, Server};
use super::jsonrpc::{RpcConnection, Callback, RpcError, MessageID, RpcResolver};

pub(crate) trait EndpointOptions: Clone + Default {
    const METHOD: &'static str;
    const IMPLICIT: bool = false;

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>>;

    fn initial_options<T: TypeProvider>() -> Self {
        Self::default()
    }
}

pub(crate) struct Endpoint<T: TypeProvider, O: EndpointOptions> {
    callback: Callback<Server<T>>,
    options: O,
    registration: Registration
}

#[derive(Clone, Copy, PartialEq)]
enum Registration {
    Implicit,
    Unregistered,
    Static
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
        Endpoint {
            callback: O::default_callback(),
            options: O::initial_options::<T>(),
            registration: match O::IMPLICIT {
                true => Registration::Implicit,
                false => Registration::Unregistered
            }
        }
    }

    pub(super) fn registered(&self) -> bool {
        self.registration != Registration::Unregistered
    }

    pub(super) fn registered_options(&self) -> Option<O> {
        self.registered().then(|| self.options.clone())
    }

    pub(crate) fn options_mut(&mut self) -> &mut O {
        &mut self.options
    }

    pub(crate) fn set_callback(&mut self, connection: &mut Connection<T>, callback: Option<Callback<Server<T>>>) {
        match (self.registration, &callback) {
            (Registration::Implicit, _) => (),
            (_, Some(_)) if !connection.initialized => self.registration = Registration::Static,
            (_, None) if !connection.initialized => self.registration = Registration::Unregistered,
            (Registration::Unregistered, Some(_)) => warn!("{} can't be registered after initialization", O::METHOD),
            (Registration::Static, None) => warn!("{} can't be unregistered after initialization", O::METHOD),
            (Registration::Unregistered, None) | (Registration::Static, Some(_)) => ()
        }

        self.callback = callback.unwrap_or_else(O::default_callback);
    }

    pub(crate) fn callback(&self) -> Callback<Server<T>> {
        self.callback.clone()
    }
}