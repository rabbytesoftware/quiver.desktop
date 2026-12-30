use quiver_state::domain::{ArrowDetail, ArrowPort, ArrowTarget, ArrowVariable};
use serde_json::{json, Map, Value};

pub fn manifest(detail: &ArrowDetail) -> String {
    let variables = detail.variables.iter().map(variable);
    let targets: Map<String, Value> = detail.targets.iter().map(target).collect();
    let whole = json!({
        "namespace": detail.namespace,
        "name": detail.name,
        "description": detail.description,
        "license": detail.license,
        "tags": detail.tags,
        "netbridge": detail.netbridge.iter().map(port).collect::<Vec<_>>(),
        "variables": variables.collect::<Vec<_>>(),
        "targets": targets,
    });
    format!("{whole:#}")
}

fn port(port: &ArrowPort) -> Value {
    json!({"name": port.name, "default": port.default, "required": port.required})
}

fn variable(variable: &ArrowVariable) -> Value {
    json!({
        "name": variable.name,
        "description": variable.description,
        "default": variable.default,
    })
}

fn target(target: &ArrowTarget) -> (String, Value) {
    let needs = &target.requirement;
    let needs = json!({
        "cpu_cores": needs.cpu_cores,
        "memory_gb": needs.memory_gb,
        "disk_gb": needs.disk_gb,
    });
    (target.platform.clone(), json!({"requirements": needs}))
}

#[cfg(test)]
mod tests {
    use quiver_state::domain::PortProtocol;

    use super::*;

    #[test]
    fn the_manifest_names_what_the_demo_shows_of_its_arrow() {
        let detail = ArrowDetail {
            name: "Minecraft Server".into(),
            netbridge: vec![ArrowPort {
                name: "game".into(),
                default: 25565,
                required: true,
                protocol: PortProtocol::Tcp,
            }],
            ..ArrowDetail::default()
        };
        let read: Value = serde_json::from_str(&manifest(&detail)).unwrap();
        let game = json!([{"name": "game", "default": 25565, "required": true}]);
        assert_eq!(
            (&read["name"], &read["netbridge"]),
            (&json!("Minecraft Server"), &game)
        );
    }
}
