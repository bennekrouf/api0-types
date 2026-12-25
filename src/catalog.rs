// api0-types/src/catalog.rs — the tenant's API catalog: groups, endpoints, parameters.

use serde::{Deserialize, Deserializer, Serialize};

pub fn generate_uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn default_verb() -> String {
    "GET".to_string()
}

fn default_false_string() -> String {
    "false".to_string()
}

/// Accepts either a JSON boolean or the strings "true"/"false", normalising to
/// a lowercase string. Uploaded OpenAPI configs use both spellings.
fn deserialize_flexible_bool<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::Error;

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum FlexibleBool {
        Bool(bool),
        String(String),
    }

    match FlexibleBool::deserialize(deserializer)? {
        FlexibleBool::Bool(b) => Ok(b.to_string()),
        FlexibleBool::String(s) => match s.to_lowercase().as_str() {
            "true" | "false" => Ok(s.to_lowercase()),
            _ => Err(Error::custom(
                "Invalid boolean string, must be 'true' or 'false'",
            )),
        },
    }
}

#[derive(Debug, Serialize, PartialEq, Deserialize, Clone)]
pub struct Parameter {
    pub name: String,
    #[serde(default = "String::new")]
    pub description: String,
    #[serde(
        default = "default_false_string",
        deserialize_with = "deserialize_flexible_bool"
    )]
    pub required: String,
    #[serde(default)]
    pub alternatives: Vec<String>,
}

#[derive(Debug, Serialize, PartialEq, Deserialize, Clone)]
pub struct Endpoint {
    #[serde(default = "String::new")] // Allow empty, will be auto-generated
    pub id: String,
    pub text: String,
    #[serde(default = "String::new")]
    pub description: String,
    #[serde(default)]
    pub parameters: Vec<Parameter>,
    #[serde(default = "default_verb")]
    #[serde(alias = "method")]
    pub verb: String,
    #[serde(default = "String::new")] // Allow empty, will inherit from group
    pub base: String,
    #[serde(default = "String::new")]
    pub path: String,
    #[serde(default = "String::new")]
    pub suggested_sentence: String,
    #[serde(default = "String::new")] // Allow empty, will be set by parent group
    pub group_id: String,
    /// Content-Type for the outgoing request body. `None` means `application/json`.
    ///
    /// Set it when the backend wants something else — Azure DevOps work items,
    /// for instance, take `application/json-patch+json`.
    #[serde(default)]
    pub content_type: Option<String>,
    /// JSON body to send, as a string, with `{param}` placeholders filled from the
    /// call's arguments. `None` means send the arguments object as-is.
    ///
    /// This is what lets an endpoint describe a body whose shape is not a flat
    /// object — a JSON Patch array, say. Placeholders with no matching argument
    /// cause their array element or object entry to be dropped, so optional
    /// fields can simply be left out of a call.
    #[serde(default)]
    pub body_template: Option<String>,
    /// Whether api0's own identity headers — `X-Internal-Secret`, `X-User-Email`,
    /// `X-Tenant-Id` — travel with the call. `None` inherits the group's setting,
    /// and a group that says nothing means `true`.
    ///
    /// Those headers carry the caller's email and workspace ids. Unstated on a
    /// new endpoint, they are sent only to a first-party host; set `true` for
    /// your own backend elsewhere that reads them, `false` to never send them.
    /// Re-importing or editing a group keeps what the endpoint had.
    #[serde(default)]
    pub forward_identity: Option<bool>,
    /// The fields of a JSON answer worth handing to the AI, by key name, kept
    /// at any depth: `["value", "name", "referenceName"]` keeps a list's items'
    /// names. `None` hands back the whole answer. The gateway applies it, and
    /// gives the tool a `full_response` argument for the rare call that needs
    /// everything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_fields: Option<Vec<String>>,
}

/// `Default` leaves `id` empty rather than generating one as deserialising does:
/// a default should not be random, and the store assigns an id to any group
/// that arrives without one.
#[derive(Debug, Serialize, PartialEq, Deserialize, Clone, Default)]
pub struct ApiGroup {
    #[serde(default = "generate_uuid")]
    pub id: String,
    pub name: String,
    #[serde(default = "String::new")]
    pub description: String,
    #[serde(default = "String::new")]
    pub base: String,
    #[serde(default = "String::new")]
    pub tenant_id: String,
    /// Default `forward_identity` for the group's endpoints. An endpoint that
    /// sets its own wins; `None` here leaves the default: first-party hosts only.
    #[serde(default)]
    pub forward_identity: Option<bool>,
}

// Hand-written where a serde default is not the type's zero value, so that
// `Default` and a minimal payload agree. The tests below hold them together.
impl Default for Parameter {
    fn default() -> Self {
        Self {
            name: String::new(),
            description: String::new(),
            required: default_false_string(),
            alternatives: Vec::new(),
        }
    }
}

impl Default for Endpoint {
    fn default() -> Self {
        Self {
            id: String::new(),
            text: String::new(),
            description: String::new(),
            parameters: Vec::new(),
            verb: default_verb(),
            base: String::new(),
            path: String::new(),
            suggested_sentence: String::new(),
            group_id: String::new(),
            content_type: None,
            body_template: None,
            forward_identity: None,
            response_fields: None,
        }
    }
}

#[derive(Debug, Serialize, PartialEq, Deserialize, Clone, Default)]
pub struct ApiGroupWithEndpoints {
    #[serde(flatten)]
    pub group: ApiGroup,
    pub endpoints: Vec<Endpoint>,
}

#[derive(Debug, Serialize, PartialEq, Deserialize, Clone, Default)]
pub struct ApiStorage {
    pub api_groups: Vec<ApiGroupWithEndpoints>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, Default)]
pub struct AddApiGroupRequest {
    pub email: String,
    pub api_group: ApiGroupWithEndpoints,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, Default)]
pub struct UpdateApiGroupRequest {
    pub email: String,
    pub group_id: String,
    pub api_group: ApiGroupWithEndpoints,
}

#[derive(Debug, Serialize, PartialEq, Deserialize, Clone, Default)]
pub struct UserPreferences {
    pub email: String,
    /// Ids of default endpoints the user has hidden.
    pub hidden_defaults: Vec<String>,
    pub default_tenant_id: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Deserialize, Clone, Default)]
pub struct UpdatePreferenceRequest {
    pub email: String,
    /// "hide_default" or "show_default"
    pub action: String,
    pub endpoint_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_accepts_bool_and_string() {
        let from_bool: Parameter =
            serde_json::from_str(r#"{"name":"id","required":true}"#).unwrap();
        let from_string: Parameter =
            serde_json::from_str(r#"{"name":"id","required":"TRUE"}"#).unwrap();
        assert_eq!(from_bool.required, "true");
        assert_eq!(from_string.required, "true");
    }

    #[test]
    fn endpoint_accepts_method_as_an_alias_for_verb() {
        let e: Endpoint = serde_json::from_str(r#"{"text":"t","method":"POST"}"#).unwrap();
        assert_eq!(e.verb, "POST");
    }

    #[test]
    fn defaults_match_a_minimal_payload() {
        let e: Endpoint = serde_json::from_str(r#"{"text":""}"#).unwrap();
        assert_eq!(e, Endpoint::default());
        let p: Parameter = serde_json::from_str(r#"{"name":""}"#).unwrap();
        assert_eq!(p, Parameter::default());
    }

    #[test]
    fn group_is_flattened_into_its_endpoints_wrapper() {
        let json = serde_json::to_value(ApiGroupWithEndpoints {
            group: ApiGroup {
                id: "g1".into(),
                name: "Billing".into(),
                description: String::new(),
                base: String::new(),
                tenant_id: "t1".into(),
                forward_identity: None,
            },
            endpoints: vec![],
        })
        .unwrap();
        // Flattened: `name` sits at the top level, not under `group`.
        assert_eq!(json["name"], serde_json::json!("Billing"));
        assert!(json.get("group").is_none());
    }
}
