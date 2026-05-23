# CI/CD MCP Server

[![Crates.io](https://img.shields.io/crates/v/mcp-cicd.svg)](https://crates.io/crates/mcp-cicd)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![ADK-Rust Enterprise](https://img.shields.io/badge/ADK--Rust-Enterprise-purple.svg)](https://enterprise.adk-rust.com)

CI/CD pipeline management for [ADK-Rust Enterprise](https://enterprise.adk-rust.com) agents. Provides 8 MCP tools for pipeline status, workflow logs, artifacts, reruns, deployments, and release gates via GitHub Actions.

## Architecture

<p align="center">
  <img src="https://raw.githubusercontent.com/zavora-ai/mcp-cicd/main/docs/architecture.svg" alt="CI/CD MCP Architecture" width="700"/>
</p>

## Key Principles

- **Pipeline visibility** — list runs, inspect jobs, read logs, check deployment status.
- **Governed actions** — reruns, deployments, and cancellations are write operations.
- **Artifact access** — list and download CI artifacts from pipeline runs.
- **Environment-aware** — query deployments by environment (staging, production).
- **Registry-ready** — ships with `mcp-server.toml` for ADK-Rust Enterprise onboarding.

## Tools (8)

| Tool | Purpose | Risk Class |
|------|---------|------------|
| `list_pipelines` | List CI/CD pipeline runs with branch/status filters | Read-only |
| `get_pipeline_run` | Get run details including jobs and timing | Read-only |
| `get_job_logs` | Get logs for a run or specific job (steps + status) | Read-only |
| `rerun_job` | Re-run a failed pipeline | External write |
| `download_ci_artifact` | List/download artifacts from a run | Read-only |
| `get_deployment_status` | Get deployments for an environment | Read-only |
| `trigger_deployment` | Trigger a deployment to an environment | External write |
| `cancel_pipeline` | Cancel a running pipeline | External write |

## Installation

### Build from source

```bash
git clone https://github.com/zavora-ai/mcp-cicd
cd mcp-cicd
cargo build --release
```

### Configuration

```bash
export GITHUB_TOKEN=ghp_xxxxxxxxxxxx
```

Required scopes: `repo`, `workflow`, `actions`.

### Claude Desktop

```json
{
  "mcpServers": {
    "cicd": {
      "command": "/path/to/mcp-cicd",
      "env": { "GITHUB_TOKEN": "ghp_xxxx" }
    }
  }
}
```

### Kiro

```json
{
  "mcpServers": {
    "cicd": {
      "command": "/path/to/mcp-cicd",
      "env": { "GITHUB_TOKEN": "ghp_xxxx" }
    }
  }
}
```

### Cursor / Windsurf

```json
{
  "mcpServers": {
    "cicd": {
      "command": "/path/to/mcp-cicd",
      "env": { "GITHUB_TOKEN": "ghp_xxxx" }
    }
  }
}
```

## Governance

- `trigger_deployment` requires release promotion policy in production
- `rerun_job` and `cancel_pipeline` are write operations requiring appropriate permissions
- All deployment triggers are audit-logged when used with MCP Registry

## MCP Server Manifest

```toml
server_id = "mcp_cicd"
display_name = "CI/CD MCP"
version = "1.0.0"
domain = "developer"
risk_level = "medium"
writes_allowed = "gated"
transports = ["stdio"]
governance_gates = ["deployment_requires_promotion_policy"]
```

## Contributors

<!-- ALL-CONTRIBUTORS-LIST:START -->
| [<img src="https://github.com/jkmaina.png" width="80px;" alt=""/><br /><sub><b>James Karanja Maina</b></sub>](https://github.com/jkmaina) |
|:---:|
<!-- ALL-CONTRIBUTORS-LIST:END -->

## License

Apache-2.0 — see [LICENSE](LICENSE) for details.

---

Part of the [ADK-Rust Enterprise](https://enterprise.adk-rust.com) MCP server ecosystem.
