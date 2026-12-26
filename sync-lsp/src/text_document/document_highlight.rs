//! implementation of the `textDocument/documentHighlight` request
//! 
//! # Usage
//! Whenever a user selects a range in the document, the server might want to highlight
//! references or important parts of the document via [`Server::on_document_highlight`]. For example, if the user selects a
//! break statement, the loop it breaks could be highlighted.

use crate::lifecycle::initialize::ClientCapabilities;
use crate::TypeProvider;
use crate::{Server, connection::EndpointOptions};
use crate::connection::Callback;
use super::{TextDocumentIdentifer, Position, Range, TextDocumentPositionParams};
use serde::Serialize;
use serde_repr::Serialize_repr;

#[derive(Serialize, Default, Clone)]
pub(crate) struct DocumentHighlightOptions;

/// A highlighted region of a document.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DocumentHighlight  {
    /// The range to highlight.
    pub range: Range,
    /// The kind of highlight, defaults to [`DocumentHighlightKind::Text`]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<DocumentHighlightKind>
}

/// This enum changes the way highlights are rendered.
#[repr(i32)]
#[derive(Serialize_repr, Debug)]
pub enum DocumentHighlightKind {
    /// A textual symbol.
    Text = 1,
    /// A immutable symbol, like a constant variable.
    Read = 2,
    /// A mutable symbol, like a variable.
    Write = 3
}

impl EndpointOptions for DocumentHighlightOptions {
    const METHOD: &'static str = "textDocument/documentHighlight";

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: TextDocumentPositionParams| Vec::<DocumentHighlight>::new())
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.document_highlight.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called to [highlight parts of a file](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as a highlight is requested:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the target document.
    ///     * The [`Position`] of the cursor.
    ///     * `return` - A list of highlights to display.

    pub fn on_document_highlight(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer, Position) -> Vec<DocumentHighlight>>) {
        self.text_document.document_highlight.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: TextDocumentPositionParams| {
            callback(server, params.text_document, params.position)
        })))
    }
}