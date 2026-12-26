//! implementation of the `textDocument/onSave` notification
//! 
//! # Usage
//! Whenever a document is saved, [`Server::on_save`] is invoked. Optionally,
//! [`Server::set_save_include_text`] can be used to include the content of the
//! file on save.


use crate::connection::Requirement;
use crate::lifecycle::initialize::ClientCapabilities;
use crate::{Server, TypeProvider};
use crate::connection::{Callback, EndpointOptions};
use serde::Deserialize;
use super::TextDocumentIdentifer;
use serde::Serialize;

#[derive(Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DidSaveOptions {
    include_text: bool
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DidSaveTextDocumentParams {
    text_document: TextDocumentIdentifer,
    text: Option<String>,
}


impl EndpointOptions for DidSaveOptions {
    const METHOD: &'static str = "textDocument/didSave";
    const REQUIREMENT: Requirement = Requirement::Setter("set_save_include_text");

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::notification(|_, _: DidSaveTextDocumentParams| ())
    }

    fn supported(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.synchronization.did_save
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.synchronization.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called if a [file is saved](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as a file is saved:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the saved document.
    ///     * The content of the file, if enabled via [`Server::set_save_include_text`].
    /// 
    /// This requires [`Server::set_save_include_text`] to be called first.

    pub fn on_save(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer, Option<String>)>) {
        self.text_document.did_save.set_callback(&mut self.connection, callback.map(|callback| Callback::notification(move |server, params: DidSaveTextDocumentParams| {
            callback(server, params.text_document, params.text)
        })))
    }

    /// Sets whether the content of the file should be included in the [`Server::on_save`] callback.
    /// 
    /// # Argument
    /// * `value` - If `true`, the content of the file will be included in the callback.

    pub fn set_save_include_text(&mut self, value: bool) {
        self.text_document.did_save.set_options(&mut self.connection, DidSaveOptions { include_text: value });
    }

    /// Returns whether the client supports notifying the server that a [file is saved](self).
    /// Otherwise, the callback set via [`Server::on_save`] is never called.
    /// 
    /// # Return
    /// * `true` if the client supports it, `false` otherwise.

    pub fn save_support(&self) -> bool {
        self.connection.capabilities.text_document.synchronization.did_save
    }
}