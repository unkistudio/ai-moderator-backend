# AI Moderator Backend

A lightweight Rust HTTP server that exposes AI-powered content moderation and text generation endpoints. Acts as a provider-agnostic proxy to Google Gemini or any OpenAI-compatible API (e.g. OpenRouter).

## Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/moderation` | Moderate text or image content |
| `POST` | `/generation` | Generate text from a chat conversation |

### `POST /moderation`

```json
{ "text": "optional string", "image": "optional base64 data URI" }
```

Returns:

```json
{ "safe": true }
// or
{ "safe": false, "reason": "Explanation of why the content is harmful." }
```

```bash
curl -X POST http://localhost:3000/moderation \
  -H "Content-Type: application/json" \
  -d '{"text": "I will hurt you"}'
```

### `POST /generation`

```json
{
  "messages": [{ "role": "user", "content": "Hello" }],
  "system": "optional system prompt",
  "image": "optional base64 data URI"
}
```

Returns:

```json
{ "text": "AI response" }
```

```bash
curl -X POST http://localhost:3000/generation \
  -H "Content-Type: application/json" \
  -d '{"messages": [{"role": "user", "content": "What is the capital of France?"}]}'
```

---

## Requirements

- [Rust](https://rustup.rs/) (edition 2024)
- An API key for [Google Gemini](https://aistudio.google.com/) or any [OpenRouter](https://openrouter.ai/)-compatible provider

---

## Setup

```bash
git clone https://github.com/your-org/ai-moderator-backend.git
cd ai-moderator-backend

# For Gemini:
cp .env.gemini.example .env

# For OpenRouter / OpenAI-compatible:
cp .env.openrouter.example .env
```

Edit `.env` with your values:

| Variable | Description |
|----------|-------------|
| `PORT` | Port to listen on (default: `3000`) |
| `AI_API_URL` | Base URL of the AI provider |
| `AI_MODEL` | Model name (e.g. `gemini-3-flash-preview`) |
| `AI_API_KEY` | Your API key |
| `AI_MODERATION_PROMPT` | System prompt for `/moderation`. **Must be quoted** in `.env`. |

**Provider auto-detection:** if `AI_API_URL` contains `generativelanguage`, `googleapis`, or `gemini`, the Gemini provider is used; otherwise the OpenAI-compatible (OpenRouter) provider is used.

---

## Run

### Development

```bash
cargo run
```

### Production

```bash
cargo build --release
./target/release/ai-moderator-backend
```

The release build has LTO and single codegen unit enabled for maximum optimisation.

---

## Project Structure

```
src/
├── main.rs              # Entry point, routes, request/response types
├── providers.rs         # Provider abstraction and request builders
└── providers/
    ├── gemini.rs        # Google Gemini API client
    └── openrouter.rs    # OpenRouter (OpenAI-compatible) client
```

---

## Licence

MIT
