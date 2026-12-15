# Rival Line

**Kai** — a voice-first NPC rival for the [Twilio Voice AI Hackathon](https://twilio.devpost.com/) (**Track 2**).

Callers dial a Twilio number. Conversation Relay streams speech-to-text to this Axum server over WebSocket. Kai answers with personality, record trash-talk, and challenge codes.

A `/companion` VRM page is optional eye candy for the demo video. The product is the phone call.

## Stack

- Rust + Axum (`POST/GET /twiml`, `GET /ws`)
- Twilio Conversation Relay
- OpenRouter or OpenAI for LLM (optional — local phrase shortcuts work without a key)
- Three.js VRM companion (distinct presentation from any other project)

## Setup

```bash
cp .env.example .env
# PUBLIC_BASE_URL=https://your-app.fly.dev
# OPENROUTER_API_KEY=...   # or OPENAI_API_KEY

cargo run --release
```

Point your Twilio voice number webhook to:

`https://YOUR_HOST/twiml`

Promo credit form: see Twilio hackathon Resources / Official Rules ($25, request before Jan 22).

## Tools (in-character)

- `get_rival_record` — wins / losses / taunt level
- `issue_challenge` — generates `KAI-XXXXXXXX`
- `set_taunt_level` — 1–3

Say “challenge me”, “what’s your record”, or “who are you” on the call.

## Demo video (≤ 3 min)

1. Live dial in the first 10–15 seconds.
2. Who are you → record → challenge me.
3. Interrupt mid-sentence.
4. Optional: show companion page beside the call.

## License

MIT

## Repository

https://github.com/GoldevLab/rival-line


## Live demo

- App: https://rival-line-kai.fly.dev/
- Companion: https://rival-line-kai.fly.dev/companion/
- TwiML webhook: `https://rival-line-kai.fly.dev/twiml`
