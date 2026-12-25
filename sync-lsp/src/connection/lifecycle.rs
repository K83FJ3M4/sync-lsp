use crate::TypeProvider;
use crate::lifecycle::initialize::{InitializeParams, InitializeResult, ServerCapabilities};
use crate::lifecycle::{LifecycleService, Initialized, Initialize, Shutdown, Exit, Cancel};
use crate::text_document::{TextDocumentSyncKind, TextDocumentSyncOptions};
use super::{ErrorCode, Server};
use serde_json::from_value;
use log::error;
use std::io::Error;

impl<T: TypeProvider> Default for LifecycleService<T> {
    fn default() -> Self {
        Self {
            initialize: Initialize(initialize),
            initialized: Initialized(initialized_error),
            shutdown: Shutdown(shutdown_error),
            exit: Exit(exit_error),
            cancel: Cancel(|_| ())
        }
    }
}

fn initialize(server: &mut Server<impl TypeProvider>, params: InitializeParams) -> InitializeResult {
    server.lifecycle.initialize = Initialize(initialize_error);
    server.lifecycle.initialized = Initialized(initialized);

    if let Some(options) = params.initialization_options {
        server.initialization_options = match from_value(options) {
            Ok(options) => Some(options),
            Err(error) => {
                error!("Failed to deserialize initialization options: {}", error);
                None
            }
        };
    };
    
    server.capabilities = params.capabilities;
    server.process_id = params.process_id;
    server.root_uri = params.root_uri
        .or(params.root_path);

    server.connection.initialized = true;

    let text_document = &mut server.text_document;
    text_document.completion.options_mut().resolve_provider = text_document.resolve_completion.registered();
    text_document.code_lens.options_mut().resolve_provider = text_document.resolve_code_lens.registered();
    text_document.document_link.options_mut().resolve_provider = text_document.resolve_document_link.registered();

    InitializeResult {
        capabilities: ServerCapabilities {
            text_document_sync: Some(TextDocumentSyncOptions {
                open_close: server.text_document.did_open.registered() | server.text_document.did_close.registered(),
                change: match server.text_document.did_change.registered() {
                    true => server.text_document.sync_kind,
                    false => TextDocumentSyncKind::None
                },
                will_save: server.text_document.will_save.registered(),
                will_save_wait_until: server.text_document.will_save_wait_until.registered(),
                save: server.text_document.did_save.registered_options()
            }),
            completion_provider: server.text_document.completion.registered_options(),
            execute_command_provider: server.workspace.execute_command.registered_options(),
            signature_help_provider: server.text_document.signature_help.registered_options(),
            document_on_type_formatting_provider: server.text_document.on_type_formatting.registered_options(),
            code_lens_provider: server.text_document.code_lens.registered_options(),
            document_link_provider: server.text_document.document_link.registered_options(),
            hover_provider: server.text_document.hover.registered(),
            definition_provider: server.text_document.definition.registered(),
            references_provider: server.text_document.references.registered(),
            document_highlight_provider: server.text_document.document_highlight.registered(),
            document_symbol_provider: server.text_document.document_symbol.registered(),
            workspace_symbol_provider: server.workspace.symbol.registered(),
            code_action_provider: server.text_document.code_action.registered(),
            document_formatting_provider: server.text_document.formatting.registered(),
            document_range_formatting_provider: server.text_document.range_formatting.registered(),
            rename_provider: server.text_document.rename.registered(),
        }
    }
}

fn initialized(server: &mut Server<impl TypeProvider>) {
    server.lifecycle.initialized = Initialized(initialized_error);
    server.lifecycle.shutdown = Shutdown(shutdown);
}

fn shutdown(server: &mut Server<impl TypeProvider>) {
    server.lifecycle.shutdown = Shutdown(shutdown_error);
    server.lifecycle.exit = Exit(exit);
}

fn exit(server: &mut Server<impl TypeProvider>) {
    server.connection.exited = true;
}

fn initialize_error(server: &mut Server<impl TypeProvider>, _: InitializeParams) -> InitializeResult {
    server.connection.error(
        ErrorCode::InvalidRequest,
        "Server has already been initialized".to_string()
    )
}

fn initialized_error(server: &mut Server<impl TypeProvider>) {
    server.connection.error::<()>(
        ErrorCode::InvalidRequest,
        "Only an uninitialized server may be initialized".to_string()
    );
}

fn shutdown_error(server: &mut Server<impl TypeProvider>) {
    server.connection.error::<()>(
        ErrorCode::ServerNotInitialized,
        "Only an initialized server may be shut down".to_string()
    );
}

fn exit_error(server: &mut Server<impl TypeProvider>) {
    server.connection.exited = true;
    *server.connection.transport.error() = Some(Error::other(
        "Only a shut down server may be exited"
    ));
}
