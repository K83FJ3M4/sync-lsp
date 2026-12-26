//! Implementation of the `workspace/symbol` request.
//! 
//! # Usage
//! In the language server protocol symbols are defined as any kind of symbol used in a
//! programming language. These symbols are commonly used resolve their specific
//! location in a source file. They can either be queried for a specific file or,
//! like in this case, for the whole workspace using [`Server::on_symbol`].

use crate::lifecycle::initialize::ClientCapabilities;
use crate::TypeProvider;
use crate::text_document::Location;
use crate::{Server, connection::EndpointOptions};
use crate::connection::Callback;
use serde::{Deserialize, Serialize};
use serde_repr::Serialize_repr;

#[derive(Serialize, Default, Clone)]
pub(crate) struct SymbolOptions;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkspaceSymbolParams  {
    query: String
}

/// Denotes any kind of symbol used in a programming language, for example variables, functions, classes, interfaces etc.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SymbolInformation {
    /// The name of this symbol as it should appear in a user interface.
    pub name: String,
    /// A variant of [`SymbolKind`]
    pub kind: SymbolKind,
    /// The location of this symbol in the source code. Optionally this location
    /// may contain more than just the symbol itself, like visibility modifiers.
    pub location: Location,
    /// A optional name of another symbol containing this one.
    /// For example the name of a class containing this symbol as a method.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_name: Option<String>
}

/// This enum contain various kinds of symbols, which are mainly used
/// in the user interface and attached to [`SymbolInformation`]
#[repr(i32)]
#[derive(Serialize_repr, Debug)]
pub enum SymbolKind {
    File = 1,
    Module = 2,
    Namespace = 3,
    Package = 4,
    Class = 5,
    Method = 6,
    Property = 7,
    Field = 8,
    Constructor = 9,
    Enum = 10,
    Interface = 11,
    Function = 12,
    Variable = 13,
    Constant = 14,
    String = 15,
    Number = 16,
    Boolean = 17,
    Array = 18,
}

impl EndpointOptions for SymbolOptions {
    const METHOD: &'static str = "workspace/symbol";

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: WorkspaceSymbolParams| Vec::<SymbolInformation>::new())
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.workspace.symbol.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be used to [resolve symbols](self) in a workspace.
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as the corresponding request is received:
    ///     * The server instance receiving the response.
    ///     * A possibly empty query string that is used to filter the symbols.
    
    pub fn on_symbol(&mut self, callback: Option<fn(&mut Server<T>, String) -> Vec<SymbolInformation>>) {
        self.workspace.symbol.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: WorkspaceSymbolParams| {
            callback(server, params.query)
        })))
    }
}