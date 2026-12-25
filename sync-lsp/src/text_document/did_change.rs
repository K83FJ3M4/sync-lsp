//! implementation of the `textDocument/didChange` notification
//! 
//! # Usage
//! Whenever a document is changed, [`Server::on_change`] is invoked.
//! The client should only send this if it claimed ownership of the document
//! via [`Server::on_open`] before.

use crate::connection::Requirement;
use crate::lifecycle::initialize::ClientCapabilities;
use serde::Serialize;
use crate::TypeProvider;
use crate::{Server, connection::EndpointOptions};
use crate::connection::Callback;
use serde::Deserialize;
use super::{TextDocumentSyncKind, VersionedTextDocumentIdentifier, Range};

#[derive(Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DidChangeOptions {
    pub(crate) sync_kind: TextDocumentSyncKind
}

/// A change to a text document.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TextDocumentContentChangeEvent {
    /// If range is omitted, the new text is considered to be the full content of the document.
    pub range: Option<Range>,
    /// The length of the range that got replaced.
    pub range_length: Option<i32>,
    /// The new text of the range/document.
    pub text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DidChangeTextDocumentParams {
    text_document: VersionedTextDocumentIdentifier,
    content_changes: Vec<TextDocumentContentChangeEvent>
}

impl EndpointOptions for DidChangeOptions {
    const METHOD: &'static str = "textDocument/didChange";
    const REQUIREMENT: Requirement = Requirement::Setter("set_document_sync");

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::notification(|_, _: DidChangeTextDocumentParams| ())
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.synchronization.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called if a [change to a file](self) is detected.
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as a change is detected:
    ///     * The server instance receiving the response.
    ///     * The [`VersionedTextDocumentIdentifier`] of the document that changed.
    ///     * The [`Vec<TextDocumentContentChangeEvent>`] that contains the changes to the document.
    /// 
    /// This requires [`Server::set_document_sync`] to be called first.
    
    pub fn on_change(&mut self, callback: Option<fn(&mut Server<T>, VersionedTextDocumentIdentifier, Vec<TextDocumentContentChangeEvent>)>) {
        self.text_document.did_change.set_callback(&mut self.connection, callback.map(|callback| Callback::notification(move |server, params: DidChangeTextDocumentParams| {
            callback(server, params.text_document, params.content_changes)
        })));
    }

    /// Sets whether [changes](self) contain the full document or only the edited ranges.
    /// 
    /// # Argument
    /// * `sync_kind` - The [`TextDocumentSyncKind`] that is used by the client.

    pub fn set_document_sync(&mut self, sync_kind: TextDocumentSyncKind) {
        self.text_document.did_change.set_options(&mut self.connection, DidChangeOptions { sync_kind });
    }
}
