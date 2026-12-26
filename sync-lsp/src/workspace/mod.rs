//! Contains various notifications and request related to a workspace.
//! 
//! A workspace is a collection of files that belong to a certain project.
//! The language server protocol usually operates on a workspace level.

use serde::Deserialize;
use crate::lifecycle::initialize::DynamicRegistration;
use crate::text_document::semantic_tokens::SemanticTokensWorkspaceCapabilities;
use crate::{connection::{Callback, Endpoint, EndpointOptions}, Server, TypeProvider};
use self::{did_change_configuration::DidChangeConfigurationOptions, did_change_watched_files::DidChangeWatchedFilesOptions, symbol::SymbolOptions, execute_command::ExecuteCommandOptions, apply_edit::ApplyEdit};

pub mod did_change_configuration;
pub mod did_change_watched_files;
pub mod symbol;
pub mod execute_command;
pub mod apply_edit;

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct WorkspaceClientCapabilities {
    apply_edit: bool,
    did_change_watched_files: DynamicRegistration,
    symbol: DynamicRegistration,
    execute_command: DynamicRegistration,
    pub(super) semantic_tokens: SemanticTokensWorkspaceCapabilities
}

/// This struct contains all workspace endpoints, which are mainly used to resolve callbacks.
pub(crate) struct WorkspaceService<T: TypeProvider> {
    pub(super) did_change_configuration: Endpoint<T, DidChangeConfigurationOptions>,
    pub(super) did_change_watched_files: Endpoint<T, DidChangeWatchedFilesOptions>,
    pub(super) symbol: Endpoint<T, SymbolOptions>,
    pub(super) execute_command: Endpoint<T, ExecuteCommandOptions>,
    /// Apply edit is a server side request, which is why it isn't an endpoint.
    apply_edit: ApplyEdit<T>
}

impl<T: TypeProvider> WorkspaceService<T> {
    pub(super) fn resolve(&self, method: &str) -> Option<Callback<Server<T>>> {
        match method {
            DidChangeConfigurationOptions::METHOD => Some(self.did_change_configuration.callback()),
            SymbolOptions::METHOD => Some(self.symbol.callback()),
            ExecuteCommandOptions::METHOD => Some(self.execute_command.callback()),
            ApplyEdit::<T>::METHOD => Some(self.apply_edit.callback()),
            DidChangeWatchedFilesOptions::METHOD => Some(self.did_change_watched_files.callback()),
            _ => None
        }
    }
}

impl<T: TypeProvider> Default for WorkspaceService<T> {
    fn default() -> Self {
        WorkspaceService {
            did_change_configuration: Endpoint::new(),
            did_change_watched_files: Endpoint::new(),
            symbol: Endpoint::new(),
            execute_command: Endpoint::with_options(ExecuteCommandOptions::new::<T::Command>()),
            apply_edit: ApplyEdit::default(),           
        }
    }
}