//! implementation of the `textDocument/semanticTokens/*` and `workspace/semanticTokens/refresh` requests
//! 
//! # Usage
//! Semantic tokens are used for syntax highlighting based on the knowledge of the server.
//! They are requested for a whole document via [`Server::on_semantic_tokens`].
//! There are two optional ways to reduce the amount of work:
//! * [`Server::on_semantic_tokens_range`] computes only the tokens of a part of the document.
//! * [`Server::on_semantic_tokens_delta`] sends only the changes to a previous result.
//!     This library doesn't store any results, so the server has to remember them by itself.
//! 
//! If the tokens of
//! open documents change for other reasons than an edit to them, [`Connection::refresh_semantic_tokens`]
//! asks the client to request them again.
//! 
//! This is part of version 3.16 of the language server protocol, which is why older clients may not support it.

use crate::lifecycle::initialize::ClientCapabilities;
use crate::{Connection, Server, TypeProvider};
use crate::connection::{Announcement, Callback, EndpointOptions, RpcConnection};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use super::{TextDocumentIdentifer, Position, Range};

#[derive(Serialize, Clone)]
pub(crate) struct SemanticTokensOptions {
    legend: SemanticTokensLegend,
    full: SemanticTokensFullOptions,
    range: bool
}

#[derive(Serialize, Clone, Default)]
struct SemanticTokensFullOptions {
    delta: bool
}

#[derive(Serialize, Clone, Default)]
pub(crate) struct SemanticTokensDeltaOptions;

#[derive(Serialize, Clone, Default)]
pub(crate) struct SemanticTokensRangeOptions;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SemanticTokensLegend {
    token_types: &'static [SemanticTokenType],
    token_modifiers: &'static [SemanticTokenModifier]
}

pub(super) struct SemanticTokensRefresh;

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct SemanticTokensCapabilities {
    dynamic_registration: bool,
    requests: SemanticTokensRequests
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SemanticTokensRequests {
    // Both are either a boolean or an object
    full: Value,
    range: Value
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct SemanticTokensWorkspaceCapabilities {
    refresh_support: bool
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SemanticTokensParams {
    text_document: TextDocumentIdentifer
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SemanticTokensDeltaParams {
    text_document: TextDocumentIdentifer,
    previous_result_id: String
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SemanticTokensRangeParams {
    text_document: TextDocumentIdentifer,
    range: Range
}

/// The encoded tokens of a document. They can be created using [`SemanticTokens::new`].
#[derive(Serialize, Debug, Default, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTokens {
    /// Identifies this result in [`Server::on_semantic_tokens_delta`].
    /// If it is `None`, the client will always request all tokens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_id: Option<String>,
    /// Five numbers for each token: The line relative to the previous token, the start character,
    /// which is relative to the previous token if both are on the same line, the length,
    /// the [type](SemanticTokenType) and a bit for each [modifier](SemanticTokenModifier).
    pub data: Vec<u32>
}

/// The result of [`Server::on_semantic_tokens_delta`].
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(untagged)]
pub enum SemanticTokensDelta {
    /// Replaces the previous result, for example if it is not known anymore.
    Full(SemanticTokens),
    /// Changes the previous result.
    #[serde(rename_all = "camelCase")]
    Edits {
        /// Identifies the result after all edits have been applied.
        #[serde(skip_serializing_if = "Option::is_none")]
        result_id: Option<String>,
        /// The edits, which all refer to the previous result and must not overlap.
        edits: Vec<SemanticTokensEdit>
    }
}

/// An edit to [`SemanticTokens::data`].
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemanticTokensEdit {
    /// The index of the first number to replace.
    pub start: u32,
    /// The amount of numbers to remove.
    pub delete_count: u32,
    /// The numbers to insert.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub data: Vec<u32>
}

/// A highlighted part of a document. It should neither span multiple lines nor overlap with other tokens.
#[derive(Debug, Clone)]
pub struct SemanticToken {
    /// The start of the token.
    pub position: Position,
    /// The length of the token in the same unit as [`Position::character`].
    pub length: u32,
    /// The type of the token.
    pub r#type: SemanticTokenType,
    /// Additional properties of the token.
    pub modifiers: Vec<SemanticTokenModifier>
}

/// The type of a [`SemanticToken`].
#[non_exhaustive]
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum SemanticTokenType {
    Namespace,
    /// A type that doesn't fit into any other variant.
    Type,
    Class,
    Enum,
    Interface,
    Struct,
    TypeParameter,
    Parameter,
    Variable,
    Property,
    EnumMember,
    Event,
    Function,
    Method,
    Macro,
    Keyword,
    Modifier,
    Comment,
    String,
    Number,
    Regexp,
    Operator
}

/// An additional property of a [`SemanticToken`].
#[non_exhaustive]
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum SemanticTokenModifier {
    Declaration,
    Definition,
    Readonly,
    Static,
    Deprecated,
    Abstract,
    Async,
    /// The token is a variable that is being modified.
    Modification,
    Documentation,
    /// The token is part of the standard library.
    DefaultLibrary
}

impl SemanticTokenType {
    // The order has to match the declaration, since tokens refer to these by index
    const ALL: &'static [Self] = &[
        Self::Namespace,
        Self::Type,
        Self::Class,
        Self::Enum,
        Self::Interface,
        Self::Struct,
        Self::TypeParameter,
        Self::Parameter,
        Self::Variable,
        Self::Property,
        Self::EnumMember,
        Self::Event,
        Self::Function,
        Self::Method,
        Self::Macro,
        Self::Keyword,
        Self::Modifier,
        Self::Comment,
        Self::String,
        Self::Number,
        Self::Regexp,
        Self::Operator
    ];
}

impl SemanticTokenModifier {
    // The order has to match the declaration, since tokens refer to these by index
    const ALL: &'static [Self] = &[
        Self::Declaration,
        Self::Definition,
        Self::Readonly,
        Self::Static,
        Self::Deprecated,
        Self::Abstract,
        Self::Async,
        Self::Modification,
        Self::Documentation,
        Self::DefaultLibrary
    ];
}

impl SemanticTokens {
    /// Encodes a list of tokens, which can be in any order. The `result_id` is set to `None`.
    pub fn new(mut tokens: Vec<SemanticToken>) -> Self {
        tokens.sort_by_key(|token| (token.position.line, token.position.character));

        let mut data = Vec::with_capacity(tokens.len() * 5);
        let (mut line, mut character) = (0, 0);

        for SemanticToken { position, length, r#type, modifiers } in tokens {
            if position.line != line { character = 0; }

            data.extend([
                (position.line - line) as u32,
                (position.character - character) as u32,
                length,
                r#type as u32,
                modifiers.into_iter().fold(0, |bits, modifier| bits | 1 << modifier as u32)
            ]);

            (line, character) = (position.line, position.character);
        }

        SemanticTokens { result_id: None, data }
    }
}

impl SemanticTokensRequests {
    fn full(&self) -> bool {
        !matches!(self.full, Value::Null | Value::Bool(false))
    }

    fn delta(&self) -> bool {
        self.full.get("delta") == Some(&Value::Bool(true))
    }

    fn range(&self) -> bool {
        !matches!(self.range, Value::Null | Value::Bool(false))
    }
}

impl SemanticTokensOptions {
    pub(super) const FULL_METHOD: &'static str = "textDocument/semanticTokens/full";
}

impl Default for SemanticTokensOptions {
    fn default() -> Self {
        SemanticTokensOptions {
            legend: SemanticTokensLegend {
                token_types: SemanticTokenType::ALL,
                token_modifiers: SemanticTokenModifier::ALL
            },
            full: SemanticTokensFullOptions::default(),
            range: false
        }
    }
}

impl EndpointOptions for SemanticTokensOptions {
    const METHOD: &'static str = "textDocument/semanticTokens";

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: SemanticTokensParams| SemanticTokens::default())
    }

    fn supported(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.semantic_tokens.requests.full()
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.text_document.semantic_tokens.dynamic_registration
    }
}

impl EndpointOptions for SemanticTokensDeltaOptions {
    const METHOD: &'static str = "textDocument/semanticTokens/full/delta";
    const ANNOUNCEMENT: Announcement = Announcement::Never;

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: SemanticTokensDeltaParams| SemanticTokens::default())
    }
}

impl EndpointOptions for SemanticTokensRangeOptions {
    const METHOD: &'static str = "textDocument/semanticTokens/range";
    const ANNOUNCEMENT: Announcement = Announcement::Never;

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::request(|_, _: SemanticTokensRangeParams| SemanticTokens::default())
    }
}

impl SemanticTokensRefresh {
    pub(super) const METHOD: &'static str = "workspace/semanticTokens/refresh";

    pub(super) fn callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::response(|_, _: (), _: IgnoredAny| ())
    }
}

impl<T: TypeProvider> Server<T> {

    /// Sets the callback that will be called to [compute the semantic tokens](self) of a document.
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as semantic tokens are requested:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the target document.
    ///     * `return` - The [`SemanticTokens`] of the whole document.

    pub fn on_semantic_tokens(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer) -> SemanticTokens>) {
        self.text_document.semantic_tokens.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: SemanticTokensParams| {
            callback(server, params.text_document)
        })))
    }

    /// Sets the callback that will be called to [compute the changes to previous semantic tokens](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as the changes are requested:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the target document.
    ///     * The `result_id` of the previous result.
    ///     * `return` - The changes or all tokens of the document.
    /// 
    /// This is only announced to the client if [`Server::on_semantic_tokens`] is used too.

    pub fn on_semantic_tokens_delta(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer, String) -> SemanticTokensDelta>) {
        let delta = callback.is_some();
        self.text_document.semantic_tokens_delta.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: SemanticTokensDeltaParams| {
            callback(server, params.text_document, params.previous_result_id)
        })));
        self.text_document.semantic_tokens.update_options(&mut self.connection, |options| options.full.delta = delta);
    }

    /// Sets the callback that will be called to [compute the semantic tokens](self) of a part of a document.
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as semantic tokens are requested:
    ///     * The server instance receiving the response.
    ///     * The [`TextDocumentIdentifer`] of the target document.
    ///     * The [`Range`] of the document for which tokens are requested.
    ///     * `return` - The [`SemanticTokens`] in the given range.
    /// 
    /// This is only announced to the client if [`Server::on_semantic_tokens`] is used too.

    pub fn on_semantic_tokens_range(&mut self, callback: Option<fn(&mut Server<T>, TextDocumentIdentifer, Range) -> SemanticTokens>) {
        let range = callback.is_some();
        self.text_document.semantic_tokens_range.set_callback(&mut self.connection, callback.map(|callback| Callback::request(move |server, params: SemanticTokensRangeParams| {
            callback(server, params.text_document, params.range)
        })));
        self.text_document.semantic_tokens.update_options(&mut self.connection, |options| options.range = range);
    }

    /// Returns whether the client supports [semantic tokens](self).
    /// Otherwise, the callback set via [`Server::on_semantic_tokens`] is never called.
    /// 
    /// # Return
    /// * `true` if the client supports it, `false` otherwise.

    pub fn semantic_tokens_support(&self) -> bool {
        SemanticTokensOptions::supported(&self.connection.capabilities)
    }

    /// Returns whether the client supports [changes to previous semantic tokens](self).
    /// Otherwise, the callback set via [`Server::on_semantic_tokens_delta`] is never called.
    /// 
    /// # Return
    /// * `true` if the client supports it, `false` otherwise.

    pub fn semantic_tokens_delta_support(&self) -> bool {
        self.connection.capabilities.text_document.semantic_tokens.requests.delta()
    }

    /// Returns whether the client supports [semantic tokens](self) for a part of a document.
    /// Otherwise, the callback set via [`Server::on_semantic_tokens_range`] is never called.
    /// 
    /// # Return
    /// * `true` if the client supports it, `false` otherwise.

    pub fn semantic_tokens_range_support(&self) -> bool {
        self.connection.capabilities.text_document.semantic_tokens.requests.range()
    }
}

impl<T: TypeProvider> Connection<T> {

    /// Asks the client to request the [semantic tokens](self) of all open documents again.
    /// 
    /// # Arguments
    /// * `result` - A boolean indicating whether the request was sent.
    ///     This is always `false` if the client doesn't [support it](Connection::refresh_semantic_tokens_support).

    pub fn refresh_semantic_tokens(&mut self) -> bool {
        self.refresh_semantic_tokens_support() && self.request(SemanticTokensRefresh::METHOD, (), Value::Null)
    }

    /// Returns whether the client supports [refreshing semantic tokens](self).
    /// 
    /// # Return
    /// * `true` if the client supports it, `false` otherwise.

    pub fn refresh_semantic_tokens_support(&self) -> bool {
        self.capabilities.workspace.semantic_tokens.refresh_support
    }
}
