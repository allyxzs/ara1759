# ARA 1759 — Cuaderno de Lances de Judo

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1759 logo">

> Lances, agarres y arcos de randori en un solo tatami.

## Qué hace

Planifica una sesión de judo por grado (1–6), minutos, enfoque (lances, agarres, randori o suelo) y diferencia de peso del compañero. El ukemi siempre abre la sesión; la lucha de agarres y el randori ocupan proporciones según el enfoque; un catálogo de 17 lances de las familias te, ashi, koshi y sutemi se selecciona cubriendo familias primero y llenando los minutos restantes por ajuste de dificultad, con lances de sacrificio despriorizados contra compañeros mucho más pesados o ligeros. Informa lances entrenados, rounds de randori de 4 minutos, minutos de ukemi y cobertura de familias. El héroe dibuja cada ítem como arco de lance sobre el tatami.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (sin conexión, determinista)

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

## Cómo ejecutarlo

```console
./bin/ara1759 serve        # http://127.0.0.1:17590
./bin/ara1759 plan exemplo/judo.json
./bin/ara1759 grafico assets/grafico.svg
make check
```

Solo local: el servidor escucha en `127.0.0.1:17590`. Sin red, sin telemetría, sin dependencias — solo la biblioteca estándar de Rust. La interfaz web es trilingüe completa (selector EN/PT/ES, preferencia guardada en el navegador, inglés por defecto).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1759","porta":17590}` · `GET /api/demo` · `POST /api/plan` con el JSON de ejemplo.

## Pruebas

`make check` ejecuta la suite de pruebas (incluida la cobertura trilingüe de UI/README), regenera el gráfico y lo compara byte a byte, y ejecuta la demo y el comando principal con el ejemplo incluido.

## Privacidad

Todo corre en tu máquina. Tus datos nunca salen de `127.0.0.1`; la única preferencia guardada es el idioma de la interfaz en localStorage.

## Límites honestos

Un cuaderno no enseña kuzushi, timing ni caída segura — entrena con un sensei cualificado, toca claro y respeta al compañero. Las notas de dificultad son heurísticas didácticas. Es ayuda de planificación, no consejo médico ni de entrenador.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
