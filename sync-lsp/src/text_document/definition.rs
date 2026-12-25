//! implementation of the `textDocument/definition` request
//! 
//! # Usage
//! [`Server::on_definition`] is invoked, to compute the definition
//! of a symbol at a given cursor position.

use crate::lifecycle::initialize::ClientCapabilities;
use serde::Serialize;
use crate::TypeProvider;
use crate::{Server, connection::EndpointOptions};
use crate::connection::Callback;
use super::{TextDocumentIdentifer, TextDocumentPositionParams, Location, Position};

#[derive(Serialize, Default, Clone)]
pub(crate) struct DefinitionOptions;

impl EndpointOptions for DefinitionOptions {
    const METHOD: &'static str = "textDocument/definition";

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: TextDocumentPositionParams| Vec::<Location>::new())
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.definition.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called to locate a  [definition](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters to resolve a definition:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the document for which a definition is requested.
    ///    * The [`Position`] at which a definition is requested.
    ///     * `return` - A list of [`Location`]s to display.

    pub fn on_definition(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer, Position) -> Vec<Location>>) {
        self.text_document.definition.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: TextDocumentPositionParams | {
            callback(server, params.text_document, params.position)
        })))
    }
}