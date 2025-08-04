# MindKit

A generic sequential thinking toolkit for AI reasoning systems.

## Overview

MindKit provides a framework-agnostic implementation of sequential thinking for AI systems. It allows you to integrate structured, reflective reasoning into any MCP (Model Context Protocol) server or other AI application.

## Features

- **Sequential Thinking**: Break down complex problems into structured thought chains
- **Thought Types**: Support for analytical, critical, synthesis, and validation thinking modes
- **Custom Lenses**: Apply domain-specific analysis (Rust, security, performance, etc.)
- **Revision Support**: Revise and branch previous thoughts as understanding deepens
- **Confidence Tracking**: Monitor reasoning confidence levels
- **Framework Agnostic**: Use with any MCP server implementation

## Usage

```rust
use mindkit::{SequentialThinkingInput, process_sequential_thinking};

let input = SequentialThinkingInput {
    thought: "Let me analyze this problem step by step".to_string(),
    next_thought_needed: true,
    thought_number: 1,
    total_thoughts: 3,
    // ... other fields
};

let result = process_sequential_thinking(input);
println!("{}", result.formatted_output);
```

## Integration Examples

### FTL SDK

```rust
use ftl_sdk::{tools, text, ToolResponse};
use mindkit::{SequentialThinkingInput, process_sequential_thinking};

tools! {
    fn sequential_thinking(input: SequentialThinkingInput) -> ToolResponse {
        let result = process_sequential_thinking(input);
        text!("{}", result.formatted_output)
    }
}
```

### Generic MCP Server

```rust
use mindkit::{SequentialThinkingInput, process_sequential_thinking};

pub fn handle_thinking_request(json_input: &str) -> Result<String, Box<dyn std::error::Error>> {
    let input: SequentialThinkingInput = serde_json::from_str(json_input)?;
    let result = process_sequential_thinking(input);
    
    if result.is_error {
        Err(result.formatted_output.into())
    } else {
        Ok(result.formatted_output)
    }
}
```

## License

Licensed under the Apache License, Version 2.0.