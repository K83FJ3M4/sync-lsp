use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use crate::{Connection, Server, TypeProvider};
use crate::connection::{Callback, RpcConnection};

pub(super) struct RegisterCapability;
pub(super) struct UnregisterCapability;

#[derive(Serialize)]
struct RegistrationParams {
    registrations: [Registration; 1]
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Registration {
    id: String,
    method: &'static str,
    register_options: Value
}

#[derive(Serialize)]
struct UnregistrationParams {
    // This typo is part of the protocol
    unregisterations: [Unregistration; 1]
}

#[derive(Serialize)]
struct Unregistration {
    id: String,
    method: &'static str
}

// A successful response only contains null, while the default is used for errors
#[derive(Default)]
struct Accepted(bool);

impl<'de> Deserialize<'de> for Accepted {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        IgnoredAny::deserialize(deserializer)?;
        Ok(Accepted(true))
    }
}

impl RegisterCapability {
    pub(super) const METHOD: &'static str = "client/registerCapability";

    pub(super) fn callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::response(|server: &mut Server<T>, (id, _): (u32, String), Accepted(accepted)| {
            if !accepted { server.connection.rejected_registrations.insert(id); }
        })
    }
}

impl UnregisterCapability {
    pub(super) const METHOD: &'static str = "client/unregisterCapability";

    pub(super) fn callback<T: TypeProvider>() -> Callback<Server<T>> {
        Callback::response(|_, _: (u32, String), _: Accepted| ())
    }
}

impl<T: TypeProvider> Connection<T> {
    pub(crate) fn register(&mut self, method: &'static str, register_options: Value) -> Option<u32> {
        self.last_registration += 1;
        let id = self.last_registration;

        self.request(RegisterCapability::METHOD, (id, method), RegistrationParams {
            registrations: [Registration { id: id.to_string(), method, register_options }]
        }).then_some(id)
    }

    pub(crate) fn unregister(&mut self, id: u32, method: &'static str) {
        self.request(UnregisterCapability::METHOD, (id, method), UnregistrationParams {
            unregisterations: [Unregistration { id: id.to_string(), method }]
        });
    }
}
