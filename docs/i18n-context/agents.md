# agents

Settings, AI agents: lets AI coding agents (like Claude Code) on this computer connect to
Loner-Strike's Tools and servers through a local bridge (MCP) or HTTP with a token. Read by
technical users; it's about permissions and safety.

## Terms

- **AI agent / coding agent**: an AI program that can use tools, not a human agent.
- **token**: a secret access key. **bridge / stdio bridge**: the small program agents start to talk to the app (stdio is a technical term; keep).
- **port**: a network port number. **HTTP**: keep.
- **nav**: the bots' navigation file for a map. **Tools (Beta)**: the app's map/mode tools section.
- Keep: Claude Code, Loner-Strike, HTTP, stdio, 1024, 65535.

## Keys

- `connect.title` / `changes.title`: toggle titles; `changes.label`: accessible label of that toggle; `changes.ask`: confirm dialog when turning it on.
- `copiedInto`: `{{where}}` is the agent app's name or config file.
- `notAllowed`, `didnTWork`, `done`: short result tags in the "What agents did" log.
- `token.new`: button; `token.made`: toast.
- `setup.agent`: label of a dropdown choosing which agent program to set up.
- `making`, `clearing`: busy labels.
