use crate::TypeProvider;
use crate::lifecycle::initialize::{InitializeParams, InitializeResult, ServerCapabilities};
use crate::lifecycle::{LifecycleService, Initialized, Initialize, Shutdown, Exit, Cancel};
use crate::text_document::{TextDocumentSyncKind, TextDocumentSyncOptions};
use super::{CancelParams, ErrorCode, Server};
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
            cancel: Cancel(cancel)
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
    
    server.connection.capabilities = params.capabilities;
    server.process_id = params.process_id;
    server.root_uri = params.root_uri
        .or(params.root_path);

    server.connection.initialized = true;

    let open_close = server.text_document.did_open.enabled() | server.text_document.did_close.enabled();
    if open_close {
        server.text_document.did_open.register_static();
        server.text_document.did_close.register_static();
    }

    InitializeResult {
        capabilities: ServerCapabilities {
            text_document_sync: Some(TextDocumentSyncOptions {
                open_close,
                change: server.text_document.did_change.announce(&server.connection.capabilities)
                    .map_or(TextDocumentSyncKind::None, |options| options.sync_kind),
                will_save: server.text_document.will_save.announce(&server.connection.capabilities).is_some(),
                will_save_wait_until: server.text_document.will_save_wait_until.announce(&server.connection.capabilities).is_some(),
                save: server.text_document.did_save.announce(&server.connection.capabilities)
            }),
            completion_provider: server.text_document.completion.announce(&server.connection.capabilities),
            execute_command_provider: server.workspace.execute_command.announce(&server.connection.capabilities),
            signature_help_provider: server.text_document.signature_help.announce(&server.connection.capabilities),
            document_on_type_formatting_provider: server.text_document.on_type_formatting.announce(&server.connection.capabilities),
            code_lens_provider: server.text_document.code_lens.announce(&server.connection.capabilities),
            document_link_provider: server.text_document.document_link.announce(&server.connection.capabilities),
            hover_provider: server.text_document.hover.announce(&server.connection.capabilities).is_some(),
            definition_provider: server.text_document.definition.announce(&server.connection.capabilities).is_some(),
            references_provider: server.text_document.references.announce(&server.connection.capabilities).is_some(),
            document_highlight_provider: server.text_document.document_highlight.announce(&server.connection.capabilities).is_some(),
            document_symbol_provider: server.text_document.document_symbol.announce(&server.connection.capabilities).is_some(),
            workspace_symbol_provider: server.workspace.symbol.announce(&server.connection.capabilities).is_some(),
            code_action_provider: server.text_document.code_action.announce(&server.connection.capabilities).is_some(),
            document_formatting_provider: server.text_document.formatting.announce(&server.connection.capabilities).is_some(),
            document_range_formatting_provider: server.text_document.range_formatting.announce(&server.connection.capabilities).is_some(),
            rename_provider: server.text_document.rename.announce(&server.connection.capabilities).is_some(),
            semantic_tokens_provider: server.text_document.semantic_tokens.announce(&server.connection.capabilities),
        }
    }
}

fn initialized(server: &mut Server<impl TypeProvider>) {
    server.lifecycle.initialized = Initialized(initialized_error);
    server.lifecycle.shutdown = Shutdown(shutdown);
    server.connection.running = true;
    server.workspace.did_change_watched_files.register_pending(&mut server.connection);
}

fn shutdown(server: &mut Server<impl TypeProvider>) {
    server.lifecycle.shutdown = Shutdown(shutdown_error);
    server.lifecycle.exit = Exit(exit);
    server.connection.running = false;
}

fn cancel(server: &mut Server<impl TypeProvider>, params: CancelParams) {
    server.connection.cancelled_requests.remove(&params.id);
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
