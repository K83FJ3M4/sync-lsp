//! implementation of the `textDocument/documentSymbol` request
//! 
//! # Usage
//! The client can request a list of symbols from the server via [`Server::on_document_symbol`]
//! at any time. This is useful for the user to navigate to a specific symbol in a file.

use crate::lifecycle::initialize::ClientCapabilities;
use serde::Serialize;
use crate::TypeProvider;
use crate::workspace::symbol::SymbolInformation;
use crate::{Server, connection::EndpointOptions};
use crate::connection::Callback;
use super::TextDocumentIdentifer;
use serde::Deserialize;

#[derive(Serialize, Default, Clone)]
pub struct DocumentSymbolOptions;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct DocumentSymbolParams {
    text_document: TextDocumentIdentifer,
}

impl EndpointOptions for DocumentSymbolOptions {
    const METHOD: &'static str = "textDocument/documentSymbol";

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: DocumentSymbolParams| Vec::<SymbolInformation>::new())
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.document_symbol.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called to [compute document symbols](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as document symbols are requested:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the target document.
    ///     * `return` - A list of symbols to display.

    pub fn on_document_symbol(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer) -> Vec<SymbolInformation>>) {
        self.text_document.document_symbol.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: DocumentSymbolParams| {
            callback(server, params.text_document)
        })))
    }
}