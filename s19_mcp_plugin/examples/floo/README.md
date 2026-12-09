# Floo MCP example

This opt-in example loads the remote [Floo](https://getfloo.com/docs/guides/mcp) MCP server through s19's existing plugin discovery and agent loop. Floo builds and runs production web apps with your agent: hosting, Postgres, auth, scheduled jobs and storage, managed through MCP. The pinned `mcp-remote@0.14.3` bridge connects the stdio client to `https://api.getfloo.com/mcp` using Streamable HTTP and sends your Floo API key as an `Authorization: Bearer` header. The root plugin manifest stays unchanged.

Install Rust (stable) and Node.js 22 or newer, including npm/npx. Configure `ANTHROPIC_API_KEY`, `ANTHROPIC_BASE_URL` and `ANTHROPIC_MODEL` for your Anthropic-compatible model as in the chapter, and export your Floo API key:

```bash
export FLOO_KEY=<your Floo API key>
```

The bridge expands `${FLOO_KEY}` from this environment when it builds the `Authorization` header; the key never appears in the manifest. From the repository root:

```bash
cd s19_mcp_plugin/examples/floo
cargo run -p s19_mcp_plugin --example floo_apps
```

Run in an interactive terminal from this directory so the loader discovers its `.claude-plugin/plugin.json`. On first use, npx downloads the pinned bridge from npm. Both installation and MCP calls need network access.

The example checks discovery of the `list_orgs` and `list_apps` tools, then asks the model to list your organizations and summarize the apps in the first one. It uses the same `LoopState::agent_loop`, native tool pool and permission manager as s19. `Default` mode is retained: Floo's read tools (`list_*`, `get_*`) are classified read-only by the chapter's existing classifier, while write tools such as `create_app`, `plan_deploy` and `set_env_var` require approval. Review each requested tool and its arguments, and choose **allow once** for each write call. Do not switch modes or choose **always allow** to reproduce per-call approval. A 180-second asynchronous timeout bounds the example; interactive prompts still require a response.

For the chapter's full interactive UI, run `cargo run -p s19_mcp_plugin` here, choose **default**, then ask:

> Use Floo list_apps to show my apps, then plan a deploy for one of them with plan_deploy and show me the plan before changing anything.

The current chapter sends a 500-character tool-result preview to the model. Long results may lose entries or useful detail. Connection failures, denied permissions and remote tool errors must not be interpreted as a successful inventory. See the [Floo MCP guide](https://getfloo.com/docs/guides/mcp) for the full tool list and current limits.
