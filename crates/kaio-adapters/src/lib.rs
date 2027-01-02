use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AdapterError {
    #[error("adapter is unavailable: {0}")]
    Unavailable(String),
    #[error("operation unsupported by adapter: {0}")]
    Unsupported(&'static str),
    #[error("protocol error: {0}")]
    Protocol(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    CodexAppServer,
    Acp,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentCapabilities {
    pub can_cancel: bool,
    pub can_resume: bool,
    pub supports_approvals: bool,
    pub supports_mcp_memory: bool,
    pub reports_usage: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageMetrics {
    pub input_tokens: Option<u64>,
    pub cached_input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub billed_cost_micros: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub request_id: String,
    pub summary: String,
    pub command: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    ApproveOnce,
    ApproveSession,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SessionEvent {
    Started {
        seq: u64,
        kaio_thread_id: String,
        agent_session_id: Option<String>,
    },
    OutputChunk {
        seq: u64,
        kaio_thread_id: String,
        text: String,
    },
    ToolActivity {
        seq: u64,
        kaio_thread_id: String,
        tool_name: String,
        summary: String,
    },
    ApprovalRequested {
        seq: u64,
        kaio_thread_id: String,
        request: ApprovalRequest,
    },
    UsageUpdated {
        seq: u64,
        kaio_thread_id: String,
        usage: UsageMetrics,
    },
    Completed {
        seq: u64,
        kaio_thread_id: String,
    },
    Interrupted {
        seq: u64,
        kaio_thread_id: String,
        reason: String,
    },
    Error {
        seq: u64,
        kaio_thread_id: String,
        message: String,
    },
}

impl SessionEvent {
    pub fn seq(&self) -> u64 {
        match self {
            Self::Started { seq, .. }
            | Self::OutputChunk { seq, .. }
            | Self::ToolActivity { seq, .. }
            | Self::ApprovalRequested { seq, .. }
            | Self::UsageUpdated { seq, .. }
            | Self::Completed { seq, .. }
            | Self::Interrupted { seq, .. }
            | Self::Error { seq, .. } => *seq,
        }
    }

    pub fn kaio_thread_id(&self) -> &str {
        match self {
            Self::Started { kaio_thread_id, .. }
            | Self::OutputChunk { kaio_thread_id, .. }
            | Self::ToolActivity { kaio_thread_id, .. }
            | Self::ApprovalRequested { kaio_thread_id, .. }
            | Self::UsageUpdated { kaio_thread_id, .. }
            | Self::Completed { kaio_thread_id, .. }
            | Self::Interrupted { kaio_thread_id, .. }
            | Self::Error { kaio_thread_id, .. } => kaio_thread_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterDescriptor {
    pub id: String,
    pub display_name: String,
    pub kind: AgentKind,
    pub capabilities: AgentCapabilities,
}

pub fn builtin_descriptors() -> Vec<AdapterDescriptor> {
    vec![
        AdapterDescriptor {
            id: "codex-app-server".to_owned(),
            display_name: "Codex App Server".to_owned(),
            kind: AgentKind::CodexAppServer,
            capabilities: AgentCapabilities {
                can_cancel: true,
                can_resume: true,
                supports_approvals: true,
                supports_mcp_memory: true,
                reports_usage: true,
            },
        },
        AdapterDescriptor {
            id: "acp".to_owned(),
            display_name: "Agent Client Protocol (ACP)".to_owned(),
            kind: AgentKind::Acp,
            capabilities: AgentCapabilities {
                can_cancel: true,
                can_resume: false,
                supports_approvals: true,
                supports_mcp_memory: true,
                reports_usage: false,
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_descriptors_list_codex_then_acp() {
        let descriptors = builtin_descriptors();
        assert_eq!(descriptors.len(), 2);
        assert_eq!(descriptors[0].kind, AgentKind::CodexAppServer);
        assert_eq!(descriptors[1].kind, AgentKind::Acp);
    }

    #[test]
    fn session_event_round_trips_json() {
        let event = SessionEvent::ApprovalRequested {
            seq: 7,
            kaio_thread_id: "thread-123".to_owned(),
            request: ApprovalRequest {
                request_id: "req-1".to_owned(),
                summary: "Run cargo test".to_owned(),
                command: Some("cargo test".to_owned()),
            },
        };

        let json = serde_json::to_string(&event).expect("serialize event");
        let parsed: SessionEvent = serde_json::from_str(&json).expect("deserialize event");
        assert_eq!(parsed, event);
        assert_eq!(parsed.seq(), 7);
        assert_eq!(parsed.kaio_thread_id(), "thread-123");
    }
}
