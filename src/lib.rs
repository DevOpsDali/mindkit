use serde::Deserialize;
use schemars::JsonSchema;

/// Valid thought types for structured reasoning patterns
pub const VALID_THOUGHT_TYPES: &[&str] = &["analytical", "critical", "synthesis", "validation"];

/// Input structure for the thinking tool
#[derive(Deserialize, JsonSchema, Clone)]
pub struct ThinkInput {
    /// Your current thinking step, which can include regular analytical steps, revisions of previous thoughts, questions about previous decisions, realizations about needing more analysis, changes in approach, hypothesis generation, or hypothesis verification
    pub thought: String,
    
    /// True if you need more thinking, even if at what seemed like the end
    #[serde(rename = "nextThoughtNeeded")]
    pub next_thought_needed: bool,
    
    /// Current number in sequence (can go beyond initial total if needed)
    #[serde(rename = "thoughtNumber")]
    pub thought_number: u32,
    
    /// Current estimate of thoughts needed (can be adjusted up/down)
    #[serde(rename = "totalThoughts")]
    pub total_thoughts: u32,
    
    /// A boolean indicating if this thought revises previous thinking
    #[serde(rename = "isRevision", skip_serializing_if = "Option::is_none")]
    pub is_revision: Option<bool>,
    
    /// If isRevision is true, which thought number is being reconsidered
    #[serde(rename = "revisesThought", skip_serializing_if = "Option::is_none")]
    pub revises_thought: Option<u32>,
    
    /// If branching, which thought number is the branching point
    #[serde(rename = "branchFromThought", skip_serializing_if = "Option::is_none")]
    pub branch_from_thought: Option<u32>,
    
    /// Identifier for the current branch (if any)
    #[serde(rename = "branchId", skip_serializing_if = "Option::is_none")]
    pub branch_id: Option<String>,
    
    /// If reaching end but realizing more thoughts needed
    #[serde(rename = "needsMoreThoughts", skip_serializing_if = "Option::is_none")]
    pub needs_more_thoughts: Option<bool>,
    
    /// Custom analytical lens to apply (e.g., "Rust best practices", "security")
    #[serde(rename = "customLens", skip_serializing_if = "Option::is_none")]
    pub custom_lens: Option<String>,
    
    /// Type of thought for structured reasoning patterns
    /// Valid values: "analytical" (default reasoning mode), "critical" (actively looks for flaws and issues), 
    /// "synthesis" (combines multiple perspectives), "validation" (verifies conclusions)
    #[serde(rename = "thoughtType", skip_serializing_if = "Option::is_none")]
    pub thought_type: Option<String>,
    
    /// Confidence level in the current reasoning (0.0-1.0)
    #[serde(rename = "confidence", skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
}

/// Internal representation of thought data
#[derive(Clone)]
pub struct ThoughtData {
    pub thought: String,
    pub thought_number: u32,
    pub total_thoughts: u32,
    pub next_thought_needed: bool,
    pub is_revision: Option<bool>,
    pub revises_thought: Option<u32>,
    pub branch_from_thought: Option<u32>,
    pub branch_id: Option<String>,
    pub needs_more_thoughts: Option<bool>,
    pub custom_lens: Option<String>,
    pub thought_type: Option<String>,
    pub confidence: Option<f32>,
}

/// Result of processing a thinking input
pub struct ThinkResult {
    pub formatted_output: String,
    pub is_error: bool,
}

impl From<ThinkInput> for ThoughtData {
    fn from(input: ThinkInput) -> Self {
        // Auto-adjust total_thoughts if thought_number exceeds it
        let adjusted_total = if input.thought_number > input.total_thoughts {
            input.thought_number
        } else {
            input.total_thoughts
        };
        
        ThoughtData {
            thought: input.thought,
            thought_number: input.thought_number,
            total_thoughts: adjusted_total,
            next_thought_needed: input.next_thought_needed,
            is_revision: input.is_revision,
            revises_thought: input.revises_thought,
            branch_from_thought: input.branch_from_thought,
            branch_id: input.branch_id,
            needs_more_thoughts: input.needs_more_thoughts,
            custom_lens: input.custom_lens,
            thought_type: input.thought_type,
            confidence: input.confidence,
        }
    }
}

/// Core processing function that's independent of any MCP server implementation
pub fn process_thinking(input: ThinkInput) -> ThinkResult {
    // Validate input
    if input.thought_number == 0 || input.total_thoughts == 0 {
        return ThinkResult {
            formatted_output: "Error: Thought numbers must be positive".to_string(),
            is_error: true,
        };
    }
    
    // Validate thought type if provided
    if let Some(ref thought_type) = input.thought_type {
        if !VALID_THOUGHT_TYPES.contains(&thought_type.as_str()) {
            return ThinkResult {
                formatted_output: format!(
                    "Error: Invalid thought type '{}'. Valid types are: analytical, critical, synthesis, validation", 
                    thought_type
                ),
                is_error: true,
            };
        }
    }
    
    // Convert to internal representation
    let mut thought_data = ThoughtData::from(input);
    
    // Apply critical analysis if thought type is critical
    if thought_data.thought_type.as_ref().map_or(false, |t| t == "critical") {
        thought_data.thought = apply_critical_analysis(&thought_data.thought);
    }
    
    // Apply custom lens if specified
    if let Some(ref lens) = thought_data.custom_lens {
        thought_data.thought = apply_custom_lens(&thought_data.thought, lens);
    }
    
    // Adjust confidence based on critical findings
    if thought_data.thought_type.as_ref().map_or(false, |t| t == "critical") {
        if thought_data.thought.contains("⚠️") {
            // Lower confidence when critical issues are found
            thought_data.confidence = thought_data.confidence
                .map(|c| (c * 0.8).max(0.1))
                .or(Some(0.7));
        }
    }
    
    // Format the thought
    let formatted_output = format_thought(&thought_data);
    
    ThinkResult {
        formatted_output,
        is_error: false,
    }
}

/// Formats a thought for display without colors (WASM-compatible)
fn format_thought(thought_data: &ThoughtData) -> String {
    let is_revision = thought_data.is_revision.unwrap_or(false);
    let is_branch = thought_data.branch_from_thought.is_some();
    let _is_critical = thought_data.thought_type.as_ref().map_or(false, |t| t == "critical");
    
    // Determine the icon based on thought type and modes
    let icon = match thought_data.thought_type.as_ref().map(|s| s.as_str()) {
        Some("critical") => "🔍",
        Some("synthesis") => "🔗",
        Some("validation") => "✓",
        Some("analytical") | None => {
            if is_revision {
                "🔄"
            } else if is_branch {
                "🌿"
            } else if thought_data.custom_lens.is_some() {
                "🎯"
            } else {
                "💭"
            }
        }
        Some(_) => "💭", // Default for any other value
    };
    
    // Build the metadata part
    let mut metadata = format!("{} {}/{}", icon, thought_data.thought_number, thought_data.total_thoughts);
    
    // Add thought type if specified
    if let Some(thought_type) = &thought_data.thought_type {
        metadata.push_str(&format!(" [{}]", thought_type));
    }
    
    // Add custom lens info
    if let Some(lens) = &thought_data.custom_lens {
        metadata.push_str(&format!(" 🔎{}", lens));
    }
    
    // Add confidence if present
    if let Some(confidence) = thought_data.confidence {
        let confidence_pct = (confidence * 100.0) as u32;
        metadata.push_str(&format!(" {}%", confidence_pct));
    }
    
    // Add revision info
    if is_revision {
        if let Some(revises) = thought_data.revises_thought {
            metadata.push_str(&format!(" ↺#{}", revises));
        }
    }
    
    // Add branch info
    if is_branch {
        if let Some(branch_from) = thought_data.branch_from_thought {
            metadata.push_str(&format!(" └#{}", branch_from));
        }
        if let Some(branch_id) = &thought_data.branch_id {
            metadata.push_str(&format!("[{}]", branch_id));
        }
    }
    
    // Add expanding indicator
    if thought_data.needs_more_thoughts.unwrap_or(false) {
        metadata.push_str(" (+)");
    }
    
    // Format the main thought
    let formatted_thought = thought_data.thought.clone();
    
    // Single-line format with pipe separator
    format!("{} | {}", metadata, formatted_thought)
}

/// Apply critical analysis to a thought
fn apply_critical_analysis(thought: &str) -> String {
    let mut analysis = thought.to_string();
    
    // Add critical analysis markers based on content
    if thought.contains("assume") || thought.contains("probably") || thought.contains("might") {
        analysis.push_str(" [⚠️ ASSUMPTION DETECTED: Verify this claim]")
    }
    
    if thought.contains("all") || thought.contains("never") || thought.contains("always") {
        analysis.push_str(" [⚠️ ABSOLUTE STATEMENT: Consider edge cases]")
    }
    
    if thought.contains("obviously") || thought.contains("clearly") {
        analysis.push_str(" [⚠️ IMPLICIT BIAS: What might not be obvious?]")
    }
    
    analysis
}

/// Apply a custom lens filter to a thought
fn apply_custom_lens(thought: &str, lens: &str) -> String {
    let mut filtered = thought.to_string();
    
    // Apply lens-specific analysis
    match lens.to_lowercase().as_str() {
        lens if lens.contains("rust") => {
            if thought.contains("memory") || thought.contains("pointer") {
                filtered.push_str(" [🔎 RUST: Consider ownership and borrowing rules]")
            }
            if thought.contains("error") || thought.contains("fail") {
                filtered.push_str(" [🔎 RUST: Use Result<T, E> for error handling]")
            }
        },
        lens if lens.contains("security") => {
            if thought.contains("input") || thought.contains("user") {
                filtered.push_str(" [🔎 SECURITY: Validate and sanitize all inputs]")
            }
            if thought.contains("auth") || thought.contains("token") {
                filtered.push_str(" [🔎 SECURITY: Ensure proper authentication]")
            }
        },
        lens if lens.contains("performance") => {
            if thought.contains("loop") || thought.contains("iterate") {
                filtered.push_str(" [🔎 PERFORMANCE: Check algorithmic complexity]")
            }
            if thought.contains("memory") || thought.contains("allocat") {
                filtered.push_str(" [🔎 PERFORMANCE: Monitor memory usage]")
            }
        },
        _ => {
            filtered.push_str(&format!(" [🔎 {}: Applied custom perspective]", lens))
        }
    }
    
    filtered
}

/// Text wrapping utility function
#[allow(dead_code)]
fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut current_line = String::new();
    
    for word in words {
        if current_line.len() + word.len() + 1 > width {
            if !current_line.is_empty() {
                lines.push(current_line.clone());
                current_line.clear();
            }
        }
        
        if !current_line.is_empty() {
            current_line.push(' ');
        }
        current_line.push_str(word);
    }
    
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    
    if lines.is_empty() {
        lines.push(String::new());
    }
    
    lines
}