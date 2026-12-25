//! implementation of the `textDocument/didOpen` notification
//! 
//! # Usage
//! Whenever a document is opened, [`Server::on_open`] is invoked.

use crate::lifecycle::initialize::ClientCapabilities;
use serde::Serialize;
use crate::{Server, TypeProvider};
use crate::connection::{Callback, EndpointOptions};
use serde::Deserialize;
use super::DocumentUri;

#[derive(Serialize, Default, Clone)]
pub(crate) struct DidOpenOptions;

/// A document that has been opened.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TextDocumentItem {
    /// The text document's URI.
    pub uri: DocumentUri,
    /// A language identifier.
    pub language_id: String,
    /// The initial version number of the document.
    pub version: i32,
    /// The entire content of the document.
    pub text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DidOpenParams {
    text_document: TextDocumentItem,
}

impl EndpointOptions for DidOpenOptions {
    const METHOD: &'static str = "textDocument/didOpen";

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::notification(|_, _: DidOpenParams| ())
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.synchronization.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called if a [file is opened](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as a file is opened:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentItem`] of the document that has been opened.
    ///

    pub fn on_open(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentItem)>) {
        self.text_document.did_open.set_callback(&mut self.connection, callback.map(|callback| Callback::notification(move |server, params: DidOpenParams| {
            callback(server, params.text_document)
        })))
    }
}