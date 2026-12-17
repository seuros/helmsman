use super::*;
use mcp_host::protocol::meta::{CLIENT_CAPABILITIES_KEY, PROTOCOL_VERSION_KEY};
use serde_json::json;

const STATELESS: &str = "2026-07-28";

async fn request(
    server: &Server,
    version: &str,
    method: &'static str,
    mut params: Value,
) -> JsonRpcResponse {
    if version == STATELESS {
        params["_meta"] = json!({PROTOCOL_VERSION_KEY: version, CLIENT_CAPABILITIES_KEY: {}});
        let request = JsonRpcRequest::new(json!(1), method, Some(params));
        return server
            .handle_stateless_request("wire-test", request)
            .await
            .unwrap();
    }
    server
        .handle_request(
            "wire-test",
            JsonRpcRequest::new(json!(1), method, Some(params)),
        )
        .await
        .unwrap()
}

async fn call(server: &Server, version: &str, method: &'static str, params: Value) -> Value {
    let response = request(server, version, method, params).await;
    assert!(response.error.is_none(), "{response:?}");
    response.result.unwrap()
}

#[tokio::test]
async fn skills_prompts_and_resources_work_on_both_protocol_versions() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir(directory.path().join(".skills")).unwrap();
    std::fs::write(
        directory.path().join("AGENTS.md.j2"),
        "Instructions fixture",
    )
    .unwrap();
    std::fs::write(
        directory.path().join(".skills/migration_probe.j2"),
        "---\nname: Migration probe\n---\nSkill fixture",
    )
    .unwrap();

    for version in ["2025-11-25", STATELESS] {
        let helmsman = HelmsmanServer::new(
            &Config::default(),
            TemplateEngine::new(directory.path()).unwrap(),
        );
        let server = Server::builder("helmsman-test", "1")
            .with_prompts(true)
            .with_resources(true, false)
            .build();
        Arc::new(helmsman).register(&server).unwrap();
        if version != STATELESS {
            let initialized = call(
                &server,
                version,
                "initialize",
                json!({
                    "protocolVersion": version,
                    "capabilities": {},
                    "clientInfo": {"name": "wire-test", "version": "1"}
                }),
            )
            .await;
            assert_eq!(initialized["protocolVersion"], version);
            server
                .handle_request(
                    "wire-test",
                    JsonRpcRequest::notification("notifications/initialized", None),
                )
                .await;
        }

        let resources = call(&server, version, "resources/list", json!({})).await;
        assert!(
            resources["resources"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["uri"] == "skill:///")
        );
        let index = call(
            &server,
            version,
            "resources/read",
            json!({"uri": "skill:///"}),
        )
        .await;
        assert_eq!(index["contents"][0]["mimeType"], "application/json");
        let templates = call(&server, version, "resources/templates/list", json!({})).await;
        assert!(
            templates["resourceTemplates"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["uriTemplate"] == "skill:///{name}")
        );
        let skill = call(
            &server,
            version,
            "resources/read",
            json!({"uri": "skill:///migration_probe"}),
        )
        .await;
        assert!(
            skill["contents"][0]["text"]
                .as_str()
                .unwrap()
                .contains("Skill fixture")
        );
        let prompt = call(
            &server,
            version,
            "prompts/get",
            json!({"name": "skill", "arguments": {"name": "migration_probe"}}),
        )
        .await;
        assert!(
            prompt["messages"][0]["content"]["text"]
                .as_str()
                .unwrap()
                .contains("Skill fixture")
        );
        let instructions = call(
            &server,
            version,
            "prompts/get",
            json!({"name": "instructions", "arguments": {"model_id": DEFAULT_MODEL_ID}}),
        )
        .await;
        assert_eq!(
            instructions["messages"][0]["content"]["text"],
            "Instructions fixture"
        );

        for arguments in [
            json!({}),
            json!({"model_id": DEFAULT_MODEL_ID, "unknown": "value"}),
        ] {
            let response = request(
                &server,
                version,
                "prompts/get",
                json!({"name": "instructions", "arguments": arguments}),
            )
            .await;
            assert_eq!(response.error.unwrap().code, ErrorCode::INVALID_PARAMS);
        }
    }
}

#[tokio::test]
async fn stateless_client_roots_populate_the_project_context_once() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir(directory.path().join(".skills")).unwrap();
    std::fs::write(
        directory.path().join("AGENTS.md.j2"),
        "Instructions in {{ project.cwd }}",
    )
    .unwrap();
    std::fs::write(
        directory.path().join(".skills/probe.j2"),
        "Skill in {{ project.cwd }}",
    )
    .unwrap();
    let helmsman = HelmsmanServer::new(
        &Config::default(),
        TemplateEngine::new(directory.path()).unwrap(),
    );
    let server = Server::builder("helmsman-test", "1")
        .with_prompts(true)
        .with_resources(true, false)
        .build();
    Arc::new(helmsman).register(&server).unwrap();
    let ask = |method: &'static str, mut params: Value, capabilities: Value| {
        params["_meta"] = json!({
            PROTOCOL_VERSION_KEY: STATELESS,
            CLIENT_CAPABILITIES_KEY: capabilities,
        });
        let request = JsonRpcRequest::new(json!(1), method, Some(params));
        let server = &server;
        async move {
            let response = server.handle_stateless_request("wire-test", request).await;
            let response = response.unwrap();
            assert!(response.error.is_none(), "{response:?}");
            response.result.unwrap()
        }
    };
    let instructions = json!({"name": "instructions", "arguments": {"model_id": DEFAULT_MODEL_ID}});

    let rootless = ask("prompts/get", instructions.clone(), json!({})).await;
    assert_eq!(
        rootless["messages"][0]["content"]["text"],
        "Instructions in None"
    );

    let asked = ask("prompts/get", instructions.clone(), json!({"roots": {}})).await;
    assert_eq!(asked["resultType"], "input_required");
    assert_eq!(asked["inputRequests"][ROOTS]["method"], "roots/list");
    let mut retry = instructions.clone();
    retry["requestState"] = asked["requestState"].clone();
    retry["inputResponses"] = json!({ROOTS: {"roots": [{"uri": "file:///work/project"}]}});
    let rooted = ask("prompts/get", retry, json!({"roots": {}})).await;
    assert_eq!(
        rooted["messages"][0]["content"]["text"],
        "Instructions in /work/project"
    );

    let skill = ask(
        "resources/read",
        json!({"uri": "skill:///probe"}),
        json!({"roots": {}}),
    )
    .await;
    assert!(
        skill["contents"][0]["text"]
            .as_str()
            .unwrap()
            .ends_with("Skill in /work/project")
    );
}
