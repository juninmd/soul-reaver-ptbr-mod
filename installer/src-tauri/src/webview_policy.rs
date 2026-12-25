//! The webview may only reach what the interface uses, so injected markup has
//! no script source and no command beyond this list.

const CAPABILITY: &str = include_str!("../capabilities/default.json");
const CONFIG: &str = include_str!("../tauri.conf.json");

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn every_permission_names_a_single_command() {
    let capability = json(CAPABILITY);
    let permissions = capability["permissions"].as_array().unwrap();
    assert!(!permissions.is_empty());
    for permission in permissions {
        let name = permission.as_str().unwrap();
        assert!(
            name.contains(":allow-"),
            "{name} grants a whole set; list the commands instead"
        );
    }
}

#[test]
fn the_policy_only_accepts_what_the_application_ships() {
    let policy = json(CONFIG)["app"]["security"]["csp"].clone();
    assert_eq!(policy["default-src"], "'self'");
    assert_eq!(policy["script-src"], "'self'");
    assert_eq!(policy["object-src"], "'none'");
    assert!(!policy.to_string().contains("unsafe-"));
}
