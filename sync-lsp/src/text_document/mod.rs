//! A module containing all text document related functionality.

use crate::TypeProvider;
use crate::connection::{Endpoint, EndpointOptions};
use crate::lifecycle::initialize::DynamicRegistration;
use crate::{connection::Callback, Server};
use self::code_action::CodeActionOptions;
use self::code_lens::{CodeLensOptions, CodeLensResolveOptions};
use self::completion::{CompletionOptions, ResolveCompletionOptions, CompletionCapabilities};
use self::definition::DefinitionOptions;
use self::document_highlight::DocumentHighlightOptions;
use self::document_link::{DocumentLinkOptions, DocumentLinkResolveOptions};
use self::document_symbol::DocumentSymbolOptions;
use self::formatting::DocumentFormattingOptions;
use self::hover::HoverOptions;
use self::on_type_formatting::DocumentOnTypeFormattingOptions;
use self::publish_diagnostics::PublishDiagnostics;
use self::range_formatting::RangeFormattingOptions;
use self::references::ReferenceOptions;
use self::rename::RenameOptions;
use self::semantic_tokens::{
    SemanticTokensCapabilities, SemanticTokensDeltaOptions, SemanticTokensOptions,
    SemanticTokensRangeOptions, SemanticTokensRefresh
};
use self::signature_help::SignatureHelpOptions;
use self::{
    did_open::DidOpenOptions,
    did_change::DidChangeOptions,
    will_save::WillSaveOptions,
    will_save_wait_until::WillSaveWaitUntilOptions,
    did_save::DidSaveOptions,
    did_close::DidCloseOptions
};
use serde::{Serialize, Deserialize};
use serde_repr::Serialize_repr;

pub mod did_open;
pub mod did_change;
pub mod will_save;
pub mod will_save_wait_until;
pub mod did_save;
pub mod did_close;
pub mod publish_diagnostics;
pub mod completion;
pub mod hover;
pub mod signature_help;
pub mod references;
pub mod document_highlight;
pub mod document_symbol;
pub mod formatting;
pub mod range_formatting;
pub mod on_type_formatting;
pub mod definition;
pub mod code_action;
pub mod code_lens;
pub mod document_link;
pub mod rename;
pub mod semantic_tokens;

pub type DocumentUri = String;

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
struct TextDocumentPositionParams {
    pub text_document: TextDocumentIdentifer,
    pub position: Position,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TextEdit {
    pub range: Range,
    pub new_text: String,
}

#[derive(Serialize, Debug, Clone)]
pub struct Location {
    pub uri: DocumentUri,
    pub range: Range,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TextDocumentIdentifer {
    pub uri: DocumentUri,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Position {
    pub line: i32,
    /// The offset in UTF-16 code units, which is different from the byte offset if the line contains non-ASCII characters.
    pub character: i32,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VersionedTextDocumentIdentifier {
    pub uri: DocumentUri,
    pub version: i32,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct TextDocumentClientCapabilities {
    pub(super) completion: CompletionCapabilities,
    pub(super) synchronization: SynchronizationCapabilities,
    pub(super) hover: DynamicRegistration,
    pub(super) signature_help: DynamicRegistration,
    pub(super) references: DynamicRegistration,
    pub(super) document_highlight: DynamicRegistration,
    pub(super) document_symbol: DynamicRegistration,
    pub(super) formatting: DynamicRegistration,
    pub(super) range_formatting: DynamicRegistration,
    pub(super) on_type_formatting: DynamicRegistration,
    pub(super) definition: DynamicRegistration,
    pub(super) code_action: DynamicRegistration,
    pub(super) code_lens: DynamicRegistration,
    pub(super) document_link: DynamicRegistration,
    pub(super) rename: DynamicRegistration,
    pub(super) semantic_tokens: SemanticTokensCapabilities
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct SynchronizationCapabilities {
    dynamic_registration: bool,
    will_save: bool,
    will_save_wait_until: bool,
    did_save: bool
}

pub(super) struct TextDocumentService<T: TypeProvider> {
    pub(super) did_open: Endpoint<T, DidOpenOptions>,
    pub(super) did_change: Endpoint<T, DidChangeOptions>,
    pub(super) will_save: Endpoint<T, WillSaveOptions>,
    pub(super) will_save_wait_until: Endpoint<T, WillSaveWaitUntilOptions>,
    pub(super) did_save: Endpoint<T, DidSaveOptions>,
    pub(super) did_close: Endpoint<T, DidCloseOptions>,
    #[allow(unused)]
    publish_diagnostics: PublishDiagnostics,
    pub(super) completion: Endpoint<T, CompletionOptions>,
    pub(super) resolve_completion: Endpoint<T, ResolveCompletionOptions>,
    pub(super) hover: Endpoint<T, HoverOptions>,
    pub(super) signature_help: Endpoint<T, SignatureHelpOptions>,
    pub(super) references: Endpoint<T, ReferenceOptions>,
    pub(super) document_highlight: Endpoint<T, DocumentHighlightOptions>,
    pub(super) document_symbol: Endpoint<T, DocumentSymbolOptions>,
    pub(super) formatting: Endpoint<T, DocumentFormattingOptions>,
    pub(super) range_formatting: Endpoint<T, RangeFormattingOptions>,
    pub(super) on_type_formatting: Endpoint<T, DocumentOnTypeFormattingOptions>,
    pub(super) definition: Endpoint<T, DefinitionOptions>,
    pub(super) code_action: Endpoint<T, CodeActionOptions>,
    pub(super) code_lens: Endpoint<T, CodeLensOptions>,
    pub(super) resolve_code_lens: Endpoint<T, CodeLensResolveOptions>,
    pub(super) document_link: Endpoint<T, DocumentLinkOptions>,
    pub(super) resolve_document_link: Endpoint<T, DocumentLinkResolveOptions>,
    pub(super) rename: Endpoint<T, RenameOptions>,
    pub(super) semantic_tokens: Endpoint<T, SemanticTokensOptions>,
    semantic_tokens_delta: Endpoint<T, SemanticTokensDeltaOptions>,
    semantic_tokens_range: Endpoint<T, SemanticTokensRangeOptions>
}

#[repr(i32)]
#[derive(Serialize_repr, Default, Clone, Copy)]
pub enum TextDocumentSyncKind {
    None = 0,
    Full = 1,
    #[default]
    Incremental = 2
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextDocumentSyncOptions {
    pub open_close: bool,
    pub change: TextDocumentSyncKind,
    pub will_save: bool,
    pub will_save_wait_until: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save: Option<DidSaveOptions>
}

impl<T: TypeProvider> TextDocumentService<T> {
    pub(super) fn resolve(&self, method: &str) -> Option<Callback<Server<T>>> {
        match method {
            DidOpenOptions::METHOD => Some(self.did_open.callback()),
            DidChangeOptions::METHOD => Some(self.did_change.callback()),
            WillSaveOptions::METHOD => Some(self.will_save.callback()),
            WillSaveWaitUntilOptions::METHOD => Some(self.will_save_wait_until.callback()),
            DidSaveOptions::METHOD => Some(self.did_save.callback()),
            DidCloseOptions::METHOD => Some(self.did_close.callback()),
            CompletionOptions::METHOD => Some(self.completion.callback()),
            ResolveCompletionOptions::METHOD => Some(self.resolve_completion.callback()),
            HoverOptions::METHOD => Some(self.hover.callback()),
            SignatureHelpOptions::METHOD => Some(self.signature_help.callback()),
            ReferenceOptions::METHOD => Some(self.references.callback()),
            DocumentHighlightOptions::METHOD => Some(self.document_highlight.callback()),
            DocumentSymbolOptions::METHOD => Some(self.document_symbol.callback()),
            DocumentFormattingOptions::METHOD => Some(self.formatting.callback()),
            RangeFormattingOptions::METHOD => Some(self.range_formatting.callback()),
            DocumentOnTypeFormattingOptions::METHOD => Some(self.on_type_formatting.callback()),
            DefinitionOptions::METHOD => Some(self.definition.callback()),
            CodeActionOptions::METHOD => Some(self.code_action.callback()),
            CodeLensOptions::METHOD => Some(self.code_lens.callback()),
            CodeLensResolveOptions::METHOD => Some(self.resolve_code_lens.callback()),
            DocumentLinkOptions::METHOD => Some(self.document_link.callback()),
            DocumentLinkResolveOptions::METHOD => Some(self.resolve_document_link.callback()),
            RenameOptions::METHOD => Some(self.rename.callback()),
            SemanticTokensOptions::FULL_METHOD => Some(self.semantic_tokens.callback()),
            SemanticTokensDeltaOptions::METHOD => Some(self.semantic_tokens_delta.callback()),
            SemanticTokensRangeOptions::METHOD => Some(self.semantic_tokens_range.callback()),
            SemanticTokensRefresh::METHOD => Some(SemanticTokensRefresh::callback()),
            _ => None
        }
    }
}

impl<T: TypeProvider> Default for TextDocumentService<T> {
    fn default() -> Self {
        TextDocumentService {
            did_open: Endpoint::new(),
            did_change: Endpoint::new(),
            will_save: Endpoint::new(),
            will_save_wait_until: Endpoint::new(),
            did_save: Endpoint::new(),
            did_close: Endpoint::new(),
            publish_diagnostics: Default::default(),
            completion: Endpoint::new(),
            resolve_completion: Endpoint::new(),
            hover: Endpoint::new(),
            signature_help: Endpoint::new(),
            references: Endpoint::new(),
            document_highlight: Endpoint::new(),
            document_symbol: Endpoint::new(),
            formatting: Endpoint::new(),
            range_formatting: Endpoint::new(),
            on_type_formatting: Endpoint::new(),
            definition: Endpoint::new(),
            code_action: Endpoint::new(),
            code_lens: Endpoint::new(),
            resolve_code_lens: Endpoint::new(),
            document_link: Endpoint::new(),
            resolve_document_link: Endpoint::new(),
            rename: Endpoint::new(),
            semantic_tokens: Endpoint::new(),
            semantic_tokens_delta: Endpoint::new(),
            semantic_tokens_range: Endpoint::new()
        }
    }
}
