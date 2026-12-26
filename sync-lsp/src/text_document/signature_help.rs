//! implementation of the `textDocument/signatureHelp` request
//! 
//! # Usage
//! A client can request the signature of a item using [`Server::on_signature_help`].
//! Additionally, the specific characters that trigger signature help can be set via
//! [`Server::set_signature_help_trigger_characters`].

use crate::connection::Requirement;
use crate::lifecycle::initialize::ClientCapabilities;
use crate::TypeProvider;
use crate::{Server, connection::EndpointOptions};
use crate::connection::Callback;
use serde::Serialize;
use super::{TextDocumentIdentifer, TextDocumentPositionParams, Position};

#[derive(Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SignatureHelpOptions {
    trigger_characters: Vec<String>
}

/// The signature of some item.
#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct SignatureHelp {
    /// One or more signatures.
    pub signatures: Vec<SignatureInformation>,
    /// The index of the active signature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_signature: Option<u32>,
    /// The index of the active parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_parameter: Option<u32>
}

/// Represents the signature of some item.
#[derive(Serialize, Debug)]
pub struct SignatureInformation {
    /// A string representing the name of the item.
    pub label: String,
    /// Documentation of the item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation: Option<String>,
    /// The parameters of this signature.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<ParameterInformation>
}

/// Represents a parameter of a callable-signature.
#[derive(Serialize, Debug)]
pub struct ParameterInformation {
    /// The label of this parameter.
    pub label: String,
    /// The markdown documentation of this parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation: Option<String>
}

impl EndpointOptions for SignatureHelpOptions {
    const METHOD: &'static str = "textDocument/signatureHelp";
    const REQUIREMENT: Requirement = Requirement::Setter("set_signature_help_trigger_characters");

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: TextDocumentPositionParams| SignatureHelp::default())
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.signature_help.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called to [compute signature help](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as signature help is requested:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the target document.
    ///     * The [`Position`] of the cursor.
    ///     * `return` - The signature help to display.
    /// 
    /// This requires [`Server::set_signature_help_trigger_characters`] to be called first.

    pub fn on_signature_help(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer, Position) -> SignatureHelp>) {
        self.text_document.signature_help.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: TextDocumentPositionParams| {
            callback(server, params.text_document, params.position)
        })))
    }

    /// Sets the characters that trigger [signature help](self).
    /// 
    /// # Argument
    /// * `value` - The characters that trigger signature help.

    pub fn set_signature_help_trigger_characters(&mut self, value: Vec<String>) {
        self.text_document.signature_help.set_options(&mut self.connection, SignatureHelpOptions { trigger_characters: value });
    }
}