//! implementation of the `textDocument/didClose` notification
//! 
//! # Usage
//! Whenever a document is closed, [`Server::on_close`] is invoked.
//! The client should only send this if it claimed ownership of the document
//! via [`Server::on_open`] before.

use crate::lifecycle::initialize::ClientCapabilities;
use serde::Serialize;
use crate::{Server, TypeProvider};
use crate::connection::{Callback, EndpointOptions};
use serde::Deserialize;
use super::TextDocumentIdentifer;

#[derive(Serialize, Default, Clone)]
pub(crate) struct DidCloseOptions;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DidCloseTextDocumentParams {
    text_document: TextDocumentIdentifer,
}


impl EndpointOptions for DidCloseOptions {
    const METHOD: &'static str = "textDocument/didClose";

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::notification(|_, _: DidCloseTextDocumentParams| {

        })
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.synchronization.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called if a [file is closed](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as a file is closed:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the document that has been closed.
    
    pub fn on_close(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer)>) {
        self.text_document.did_close.set_callback(&mut self.connection, callback.map(|callback| Callback::notification(move |server, params: DidCloseTextDocumentParams| {
            callback(server, params.text_document)
        })))
    }
}