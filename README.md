# ARA 1759 — Judo Throw Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1759 logo">

> Throws, grips and randori arcs on one tatami.

## What it does

Plans a judo session by grade (1–6), minutes, focus (throws, grips, randori or groundwork) and partner weight difference. Ukemi always opens the session; grip fighting and randori take focus-dependent shares; a catalog of 17 throws across the te, ashi, koshi and sutemi families is selected to cover families first and then fill the remaining minutes by difficulty fit, with sacrifice throws deprioritised against much heavier or lighter partners. It reports throws drilled, 4-minute randori rounds, ukemi minutes and family coverage. The hero draws each item as a throw arc over the tatami.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, deterministic)

```console
$ ./bin/ara1759 demo
ARA 1759 Judo Throw Notebook | techniques=5 | randori_rounds=3 | ukemi_minutes=12 | families=4/4
 1. blk_ukemi                    12 min
 2. blk_grip_fighting            7 min
 3. thr_kata_guruma              7 min
 4. thr_uchi_mata                8 min
 5. thr_harai_goshi              7 min
 6. thr_tomoe_nage               6 min
 7. thr_koshi_guruma             6 min
 8. blk_randori                  15 min
 9. blk_cooldown                 3 min
note: note_ukemi
note: note_tap
note: note_instructor
```

## Run it

```console
./bin/ara1759 serve        # http://127.0.0.1:17590
./bin/ara1759 plan exemplo/judo.json
./bin/ara1759 grafico assets/grafico.svg
make check
```

Local only: the server binds to `127.0.0.1:17590`. No network calls, no telemetry, no dependencies — Rust standard library only. The web UI is fully trilingual (EN/PT/ES selector, preference saved in your browser, English by default).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1759","porta":17590}` · `GET /api/demo` · `POST /api/plan` with the example JSON.

## Tests

`make check` runs the test suite (including trilingual UI/README coverage), regenerates the chart and diffs it byte-for-byte, and runs the demo plus the main command on the bundled example.

## Privacy

Everything runs on your machine. Your data never leaves `127.0.0.1`; the only stored preference is the UI language in localStorage.

## Honest limits

A notebook cannot teach kuzushi, timing or safe falling — train under a qualified sensei, tap clearly, and respect your partner. Difficulty scores are teaching heuristics. This is a planning aid, not medical or coaching advice.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
