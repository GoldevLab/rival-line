# Twilio setup (Track 2)

Do this before the demo video and Devpost final submit.

## 1. Account + promo

1. Twilio Console → buy a voice-capable number (trial is fine for judges if outbound from Twilio works for inbound).
2. Claim the hackathon **$25 promo** via the form in [Resources / Official Rules](https://twilio.devpost.com/) **before Jan 22**.

## 2. Point the number at Rival Line

Webhook (Voice A CALL COMES IN):

- Method: `HTTP POST`
- URL: `https://rival-line-kai.fly.dev/twiml`

Env on the server:

```bash
PUBLIC_BASE_URL=https://rival-line-kai.fly.dev
OPENROUTER_API_KEY=...   # or OPENAI_API_KEY
```

`PUBLIC_BASE_URL` must be HTTPS so Conversation Relay can open `wss://…/ws`.

## 3. Deploy (Fly)

```bash
fly apps create rival-line-kai   # or use fly.toml app name
fly secrets set PUBLIC_BASE_URL=https://rival-line-kai.fly.dev OPENROUTER_API_KEY=...
fly deploy
```

Health: `GET /healthz` → `ok`  
Companion (video only): `https://rival-line-kai.fly.dev/companion/`

## 4. Smoke test

1. Dial the number.
2. Hear Kai’s welcome greeting.
3. Say “Who are you?”, “What’s your record?”, “Challenge me”.
4. Talk over him once (interrupt).

## 5. Devpost fields

- Track: **Voice-First NPC**
- Repo: https://github.com/GoldevLab/rival-line
- Demo phone number for judges
- Video ≤ 3 min starting with a live call (see `VIDEO_SCRIPT.md`)
- Visible `LICENSE` (MIT in repo root)
