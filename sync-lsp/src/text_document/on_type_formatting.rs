//! implementation of the `textDocument/onTypeFormatting` notification.
//! 
//! # Usage
//! Whenever a character is typed, [`Server::on_type_formatting`] is invoked. This could for
//! example be used to fix indentation after a bracket was typed. The characters that
//! trigger formatting are set via [`Server::set_on_type_formatting_trigger_characters`].

use crate::connection::Requirement;
use crate::lifecycle::initialize::ClientCapabilities;
use crate::TypeProvider;
use crate::{Server, connection::EndpointOptions};
use crate::connection::Callback;
use super::formatting::FormattingOptions;
use super::{TextDocumentIdentifer, TextEdit, Position};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentOnTypeFormattingOptions {
    first_trigger_character: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    more_trigger_character: Vec<String>
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DocumentOnTypeFormattingParams {
    text_document: TextDocumentIdentifer,
    position: Position,
    ch: String,
    options: FormattingOptions
}

impl EndpointOptions for DocumentOnTypeFormattingOptions {
    const METHOD: &'static str = "textDocument/onTypeFormatting";
    const REQUIREMENT: Requirement = Requirement::Setter("set_on_type_formatting_trigger_characters");

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: DocumentOnTypeFormattingParams| Vec::<TextEdit>::new())
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.on_type_formatting.dynamic_registration
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called to implement [on type formatting](self).
    ///
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as a document is formatted:
    ///     * `server` - The server on which the request was received.
    ///     * `document` - The [`TextDocumentIdentifer`] of the target document.
    ///     * `position` - The [`Position`] of the cursor.
    ///     * `options` - The [`FormattingOptions`] that specify how the document should be formatted.
    ///     * `return` - A list of edits to apply to the document.
    /// 
    /// This requires [`Server::set_on_type_formatting_trigger_characters`] to be called first.


    pub fn on_type_formatting(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer, Position, String, FormattingOptions) -> Vec<TextEdit>>) {
        self.text_document.on_type_formatting.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: DocumentOnTypeFormattingParams | {
            callback(server, params.text_document, params.position, params.ch, params.options)
        })))
    }
    
    /// Sets the characters that trigger [on type formatting](self).
    /// 
    /// # Argument
    /// * `first` - The first character that triggers formatting.
    /// * `more` - Additional characters that trigger formatting.

    pub fn set_on_type_formatting_trigger_characters(&mut self, first: String, more: Vec<String>) {
        self.text_document.on_type_formatting.set_options(&mut self.connection, DocumentOnTypeFormattingOptions {
            first_trigger_character: first,
            more_trigger_character: more
        });
    }
}
