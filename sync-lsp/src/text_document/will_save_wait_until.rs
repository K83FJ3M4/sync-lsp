//! implementation of the `textDocument/willSaveWaitUntil` notification.
//! 
//! # Usage
//! Whenever a document is about to be saved, [`Server::on_will_save_wait_until`]
//! gives the server a chance to modify the document before it is saved.

use crate::lifecycle::initialize::ClientCapabilities;
use serde::Serialize;
use crate::TypeProvider;
use crate::{Server, connection::EndpointOptions};
use crate::connection::Callback;
use serde::Deserialize;
use super::will_save::TextDocumentSaveReason;
use super::{TextDocumentIdentifer, TextEdit};

#[derive(Serialize, Default, Clone)]
pub(crate) struct WillSaveWaitUntilOptions;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WillSaveWaitUntilTextDocumentParams {
    text_document: TextDocumentIdentifer,
    reason: TextDocumentSaveReason
}

impl EndpointOptions for WillSaveWaitUntilOptions {
    const METHOD: &'static str = "textDocument/willSaveWaitUntil";

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: WillSaveWaitUntilTextDocumentParams| Vec::<TextEdit>::new())
    }

    fn supported(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.synchronization.will_save_wait_until
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.synchronization.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called to [modify a document before it is saved](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as a document is about to be saved:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the target document.
    ///     * The [`TextDocumentSaveReason`] that specifies why the document is saved.
    ///     * `return` - A list of edits to apply to the document.

    pub fn on_will_save_wait_until(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer, TextDocumentSaveReason) -> Vec<TextEdit>>) {
        self.text_document.will_save_wait_until.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: WillSaveWaitUntilTextDocumentParams| {
            callback(server, params.text_document, params.reason)
        })))
    }

    /// Returns whether the client supports [modifying a document before it is saved](self).
    /// Otherwise, the callback set via [`Server::on_will_save_wait_until`] is never called.
    /// 
    /// # Return
    /// * `true` if the client supports it, `false` otherwise.

    pub fn will_save_wait_until_support(&self) -> bool {
        self.connection.capabilities.text_document.synchronization.will_save_wait_until
    }
}