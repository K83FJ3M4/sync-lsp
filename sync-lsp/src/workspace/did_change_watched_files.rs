//! implementation of the `workspace/didChangeWatchedFiles` notification
//! 
//! # Usage
//! The [`Server::on_change_watched_files`] notification signals changes to files or folders watched by the server.
//! The recomended way for servers to collect file changes is this notification, 
//! The files to watch are set using [`Server::set_watched_files`].
//! It's not the only way though. Servers may use other ways like polling file system for changes.

use crate::connection::{Announcement, Requirement};
use crate::lifecycle::initialize::ClientCapabilities;
use serde::Serialize;
use serde_repr::Deserialize_repr;
use serde::Deserialize;
use crate::{Server, TypeProvider};
use crate::connection::{EndpointOptions, Callback};

#[derive(Serialize, Default, Clone)]
pub(crate) struct DidChangeWatchedFilesOptions {
    watchers: Vec<FileSystemWatcher>
}

#[derive(Serialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
struct FileSystemWatcher {
    glob_pattern: String
}

/// A file event that is sent by the client when a file is created, changed or deleted.
#[derive(Deserialize, Debug)]
pub struct FileEvent {
    /// A file URI.
    pub uri: String,
    /// The file change type as defined in [`FileChangeType`].
    #[serde(rename = "type")]
    pub r#type: FileChangeType
}

/// The file change type attached to every [`FileEvent`].
#[repr(i32)]
#[derive(Deserialize_repr, Debug)]
pub enum FileChangeType {
    /// Denotes the creation of a file.
    Created = 1,
    /// Denotes a change to a file.
    Changed = 2,
    /// Denotes the deletion of a file.
    Deleted = 3
}

#[derive(Deserialize)]
struct DidChangeWatchedFilesParams {
    changes: Vec<FileEvent>
}

impl<T: TypeProvider> Server<T> {
    
    /// Sets the callback that will be called when [watched files are changed](self).
    /// 
    /// # Argument
    /// * `callback` - A callback which is called with the following parameters as soon as watch file changes are received:
    ///     * The server instance receiving the response.
    ///     * A vector of [`FileEvent`]s.
    /// 
    /// This requires [`Server::set_watched_files`] to be called first.

    pub fn on_change_watched_files(&mut self, callback: Option<fn (&mut Server<T>, Vec<FileEvent>)>) {
        self.workspace.did_change_watched_files.set_callback(&mut self.connection, callback.map(|callback| Callback::notification(move |server, params: DidChangeWatchedFilesParams| {
            callback(server, params.changes)
        })))
    }

    /// Sets the files for which [`Server::on_change_watched_files`] is called.
    /// This has no effect if the client doesn't support dynamic registration of file watchers.
    /// 
    /// # Argument
    /// * `glob_patterns` - A list of glob patterns like `**/*.rs`.

    pub fn set_watched_files(&mut self, glob_patterns: Vec<String>) {
        let watchers = glob_patterns.into_iter()
            .map(|glob_pattern| FileSystemWatcher { glob_pattern })
            .collect();
        self.workspace.did_change_watched_files.set_options(&mut self.connection, DidChangeWatchedFilesOptions { watchers });
    }

    /// Returns whether the client supports [watching files](self) set via [`Server::set_watched_files`].
    /// 
    /// # Return
    /// * `true` if the client supports it, `false` otherwise.

    pub fn watched_files_support(&self) -> bool {
        self.connection.capabilities.workspace.did_change_watched_files.dynamic_registration
    }
}

impl EndpointOptions for DidChangeWatchedFilesOptions {
    const METHOD: &'static str = "workspace/didChangeWatchedFiles";
    const ANNOUNCEMENT: Announcement = Announcement::Dynamic;
    const REQUIREMENT: Requirement = Requirement::Setter("set_watched_files");

    fn default_callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::notification(|_, _: DidChangeWatchedFilesParams| ())
    }

    fn dynamic_registration(capabilities: &ClientCapabilities) -> bool {
        capabilities.workspace.did_change_watched_files.dynamic_registration
    }
}