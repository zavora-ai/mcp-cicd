use reqwest::Client;
use serde_json::{json, Value};

pub struct CiCdClient {
    client: Client,
    token: String,
}

impl CiCdClient {
    pub fn new(token: String) -> Self {
        Self { client: Client::new(), token }
    }

    async fn get(&self, path: &str) -> Result<Value, String> {
        self.client.get(&format!("https://api.github.com{}", path))
            .header("Authorization", format!("Bearer {}", self.token))
            .header("User-Agent", "mcp-cicd/1.0")
            .header("Accept", "application/vnd.github+json")
            .send().await.map_err(|e| e.to_string())?
            .json::<Value>().await.map_err(|e| e.to_string())
    }

    async fn post(&self, path: &str, body: &Value) -> Result<Value, String> {
        self.client.post(&format!("https://api.github.com{}", path))
            .header("Authorization", format!("Bearer {}", self.token))
            .header("User-Agent", "mcp-cicd/1.0")
            .header("Accept", "application/vnd.github+json")
            .json(body)
            .send().await.map_err(|e| e.to_string())?
            .json::<Value>().await.map_err(|e| e.to_string())
    }

    pub async fn list_workflow_runs(&self, owner: &str, repo: &str, branch: Option<&str>, status: Option<&str>) -> Result<Value, String> {
        let mut params = vec!["per_page=15".to_string()];
        if let Some(b) = branch { params.push(format!("branch={}", b)); }
        if let Some(s) = status { params.push(format!("status={}", s)); }
        let v = self.get(&format!("/repos/{}/{}/actions/runs?{}", owner, repo, params.join("&"))).await?;
        let runs: Vec<Value> = v["workflow_runs"].as_array().unwrap_or(&vec![]).iter().map(|r| json!({
            "id": r["id"], "name": r["name"], "status": r["status"], "conclusion": r["conclusion"],
            "branch": r["head_branch"], "event": r["event"], "created_at": r["created_at"],
            "html_url": r["html_url"], "run_attempt": r["run_attempt"],
        })).collect();
        Ok(json!({"runs": runs, "count": runs.len()}))
    }

    pub async fn get_workflow_run(&self, owner: &str, repo: &str, run_id: u64) -> Result<Value, String> {
        let r = self.get(&format!("/repos/{}/{}/actions/runs/{}", owner, repo, run_id)).await?;
        let jobs = self.get(&format!("/repos/{}/{}/actions/runs/{}/jobs", owner, repo, run_id)).await.unwrap_or(json!({}));
        let job_list: Vec<Value> = jobs["jobs"].as_array().unwrap_or(&vec![]).iter().map(|j| json!({
            "id": j["id"], "name": j["name"], "status": j["status"], "conclusion": j["conclusion"],
            "started_at": j["started_at"], "completed_at": j["completed_at"],
        })).collect();
        Ok(json!({
            "id": r["id"], "name": r["name"], "status": r["status"], "conclusion": r["conclusion"],
            "branch": r["head_branch"], "event": r["event"], "html_url": r["html_url"],
            "created_at": r["created_at"], "updated_at": r["updated_at"],
            "run_attempt": r["run_attempt"], "jobs": job_list,
        }))
    }

    pub async fn get_job_logs(&self, owner: &str, repo: &str, run_id: u64, job_id: Option<u64>) -> Result<Value, String> {
        let jobs = self.get(&format!("/repos/{}/{}/actions/runs/{}/jobs", owner, repo, run_id)).await?;
        let job_list: Vec<Value> = jobs["jobs"].as_array().unwrap_or(&vec![]).iter()
            .filter(|j| job_id.map_or(true, |id| j["id"].as_u64() == Some(id)))
            .map(|j| {
                let steps: Vec<Value> = j["steps"].as_array().unwrap_or(&vec![]).iter().map(|s| json!({
                    "name": s["name"], "status": s["status"], "conclusion": s["conclusion"], "number": s["number"],
                })).collect();
                json!({"id": j["id"], "name": j["name"], "status": j["status"], "conclusion": j["conclusion"], "steps": steps})
            }).collect();
        Ok(json!({"run_id": run_id, "jobs": job_list}))
    }

    pub async fn rerun_workflow(&self, owner: &str, repo: &str, run_id: u64) -> Result<Value, String> {
        self.post(&format!("/repos/{}/{}/actions/runs/{}/rerun", owner, repo, run_id), &json!({})).await?;
        Ok(json!({"status": "rerun_triggered", "run_id": run_id}))
    }

    pub async fn list_artifacts(&self, owner: &str, repo: &str, run_id: u64, name: Option<&str>) -> Result<Value, String> {
        let v = self.get(&format!("/repos/{}/{}/actions/runs/{}/artifacts", owner, repo, run_id)).await?;
        let artifacts: Vec<Value> = v["artifacts"].as_array().unwrap_or(&vec![]).iter()
            .filter(|a| name.map_or(true, |n| a["name"].as_str() == Some(n)))
            .map(|a| json!({"id": a["id"], "name": a["name"], "size_in_bytes": a["size_in_bytes"], "expired": a["expired"], "archive_download_url": a["archive_download_url"]}))
            .collect();
        Ok(json!({"run_id": run_id, "artifacts": artifacts, "count": artifacts.len()}))
    }

    pub async fn get_deployments(&self, owner: &str, repo: &str, environment: Option<&str>) -> Result<Value, String> {
        let env_param = environment.map(|e| format!("&environment={}", e)).unwrap_or_default();
        let v = self.get(&format!("/repos/{}/{}/deployments?per_page=10{}", owner, repo, env_param)).await?;
        let deployments: Vec<Value> = v.as_array().unwrap_or(&vec![]).iter().map(|d| json!({
            "id": d["id"], "ref": d["ref"], "environment": d["environment"],
            "task": d["task"], "created_at": d["created_at"], "creator": d["creator"]["login"],
        })).collect();
        Ok(json!({"deployments": deployments, "count": deployments.len()}))
    }

    pub async fn create_deployment(&self, owner: &str, repo: &str, ref_name: &str, environment: &str) -> Result<Value, String> {
        let v = self.post(&format!("/repos/{}/{}/deployments", owner, repo), &json!({"ref": ref_name, "environment": environment, "auto_merge": false})).await?;
        Ok(json!({"id": v["id"], "ref": v["ref"], "environment": v["environment"], "status": "created", "html_url": v["url"]}))
    }

    pub async fn cancel_workflow_run(&self, owner: &str, repo: &str, run_id: u64) -> Result<Value, String> {
        self.post(&format!("/repos/{}/{}/actions/runs/{}/cancel", owner, repo, run_id), &json!({})).await?;
        Ok(json!({"status": "cancelled", "run_id": run_id}))
    }
}
