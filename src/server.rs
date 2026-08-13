use crate::client::CiCdClient;
use adk_mcp_sdk::{HealthCheck, HealthStatus};
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    handler::server::{tool::ToolCallContext, wrapper::Parameters},
    model::{
        CacheScope, CallToolRequestParams, CallToolResponse, CancelTaskParams, CreateTaskResult, GetTaskParams,
        GetTaskResult, Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities,
        ServerInfo, UpdateTaskParams,
    },
    schemars,
    service::RequestContext,
    task_manager::{TaskExit, TaskManager, TaskOptions},
    tool, tool_router,
};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListPipelinesInput {
    pub owner: String,
    pub repo: String,
    pub branch: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetPipelineRunInput {
    pub owner: String,
    pub repo: String,
    pub run_id: u64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetJobLogsInput {
    pub owner: String,
    pub repo: String,
    pub run_id: u64,
    pub job_id: Option<u64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RerunJobInput {
    pub owner: String,
    pub repo: String,
    pub run_id: u64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DownloadCiArtifactInput {
    pub owner: String,
    pub repo: String,
    pub run_id: u64,
    pub artifact_name: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetDeploymentStatusInput {
    pub owner: String,
    pub repo: String,
    pub environment: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct TriggerDeploymentInput {
    pub owner: String,
    pub repo: String,
    pub ref_name: String,
    pub environment: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CancelPipelineInput {
    pub owner: String,
    pub repo: String,
    pub run_id: u64,
}

#[derive(Clone)]
pub struct CiCdServer {
    pub client: Arc<CiCdClient>,
    pub tasks: TaskManager,
}

#[tool_router]
impl CiCdServer {
    #[tool(description = "List CI/CD pipeline runs (GitHub Actions workflows)")]
    async fn list_pipelines(&self, Parameters(i): Parameters<ListPipelinesInput>) -> String {
        match self
            .client
            .list_workflow_runs(&i.owner, &i.repo, i.branch.as_deref(), i.status.as_deref())
            .await
        {
            Ok(v) => serde_json::to_string_pretty(&v).unwrap(),
            Err(e) => format!("Error: {}", e),
        }
    }

    #[tool(description = "Get details of a specific pipeline run including jobs and timing")]
    async fn get_pipeline_run(&self, Parameters(i): Parameters<GetPipelineRunInput>) -> String {
        match self
            .client
            .get_workflow_run(&i.owner, &i.repo, i.run_id)
            .await
        {
            Ok(v) => serde_json::to_string_pretty(&v).unwrap(),
            Err(e) => format!("Error: {}", e),
        }
    }

    #[tool(description = "Get logs for a pipeline run or specific job")]
    async fn get_job_logs(&self, Parameters(i): Parameters<GetJobLogsInput>) -> String {
        match self
            .client
            .get_job_logs(&i.owner, &i.repo, i.run_id, i.job_id)
            .await
        {
            Ok(v) => serde_json::to_string_pretty(&v).unwrap(),
            Err(e) => format!("Error: {}", e),
        }
    }

    #[tool(description = "Re-run a failed pipeline run")]
    async fn rerun_job(&self, Parameters(i): Parameters<RerunJobInput>) -> String {
        match self
            .client
            .rerun_workflow(&i.owner, &i.repo, i.run_id)
            .await
        {
            Ok(v) => serde_json::to_string_pretty(&v).unwrap(),
            Err(e) => format!("Error: {}", e),
        }
    }

    #[tool(description = "List or download artifacts from a pipeline run")]
    async fn download_ci_artifact(
        &self,
        Parameters(i): Parameters<DownloadCiArtifactInput>,
    ) -> String {
        match self
            .client
            .list_artifacts(&i.owner, &i.repo, i.run_id, i.artifact_name.as_deref())
            .await
        {
            Ok(v) => serde_json::to_string_pretty(&v).unwrap(),
            Err(e) => format!("Error: {}", e),
        }
    }

    #[tool(description = "Get deployment status for an environment")]
    async fn get_deployment_status(
        &self,
        Parameters(i): Parameters<GetDeploymentStatusInput>,
    ) -> String {
        match self
            .client
            .get_deployments(&i.owner, &i.repo, i.environment.as_deref())
            .await
        {
            Ok(v) => serde_json::to_string_pretty(&v).unwrap(),
            Err(e) => format!("Error: {}", e),
        }
    }

    #[tool(description = "Trigger a deployment workflow for an environment")]
    async fn trigger_deployment(
        &self,
        Parameters(i): Parameters<TriggerDeploymentInput>,
    ) -> String {
        match self
            .client
            .create_deployment(&i.owner, &i.repo, &i.ref_name, &i.environment)
            .await
        {
            Ok(v) => serde_json::to_string_pretty(&v).unwrap(),
            Err(e) => format!("Error: {}", e),
        }
    }

    #[tool(description = "Cancel a running pipeline")]
    async fn cancel_pipeline(&self, Parameters(i): Parameters<CancelPipelineInput>) -> String {
        match self
            .client
            .cancel_workflow_run(&i.owner, &i.repo, i.run_id)
            .await
        {
            Ok(v) => serde_json::to_string_pretty(&v).unwrap(),
            Err(e) => format!("Error: {}", e),
        }
    }
}

impl ServerHandler for CiCdServer {
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let supports_tasks = context
            .client_capabilities()
            .is_some_and(|caps| caps.supports_tasks());
        let long_running = matches!(
            request.name.as_ref(),
            "get_job_logs" | "download_ci_artifact" | "rerun_job" | "trigger_deployment"
        );
        if supports_tasks && long_running {
            let server = self.clone();
            let task = self.tasks.spawn(
                TaskOptions::new()
                    .with_ttl_ms(15 * 60 * 1000)
                    .with_poll_interval_ms(500)
                    .with_status_message(format!("Running CI/CD operation {}", request.name)),
                move |task_context| {
                    Box::pin(async move {
                        task_context.set_status_message("Waiting for the CI/CD provider");
                        let response = Self::tool_router()
                            .call(ToolCallContext::new(&server, request, context))
                            .await
                            .map_err(TaskExit::from)?;
                        match response {
                            CallToolResponse::Complete(result) => Ok(result),
                            _ => Err(TaskExit::Error(ErrorData::internal_error(
                                "nested MCP response in CI/CD task",
                                None,
                            ))),
                        }
                    })
                },
            );
            return Ok(CallToolResponse::Task(CreateTaskResult::new(task)));
        }
        Self::tool_router()
            .call(ToolCallContext::new(self, request, context))
            .await
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(Self::tool_router().list_all())
            .with_ttl_ms(3_600_000)
            .with_cache_scope(CacheScope::Public))
    }
    async fn get_task(
        &self,
        request: GetTaskParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetTaskResult, ErrorData> {
        Ok(GetTaskResult::new(self.tasks.get_task(&request.task_id)?))
    }
    async fn update_task(
        &self,
        request: UpdateTaskParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<(), ErrorData> {
        self.tasks
            .update_task(&request.task_id, request.input_responses)
    }
    async fn cancel_task(
        &self,
        request: CancelTaskParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<(), ErrorData> {
        self.tasks.cancel_task(&request.task_id)
    }
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_tasks()
                .build(),
        )
        .with_server_info(Implementation::from_build_env())
        .with_instructions(
            "CI/CD operations support SEP-2663 Tasks for logs, artifacts, reruns, and deployments."
                .to_string(),
        )
    }
}

#[async_trait::async_trait]
impl HealthCheck for CiCdServer {
    async fn check_health(&self) -> HealthStatus {
        HealthStatus {
            healthy: true,
            message: Some("operational".into()),
            latency_ms: Some(1),
        }
    }
}
