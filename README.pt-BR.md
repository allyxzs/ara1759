# ARA 1759 — Caderno de Golpes de Judô

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1759 logo">

> Golpes, pegadas e arcos de randori num tatame só.

## O que faz

Planeja uma sessão de judô por graduação (1–6), minutos, foco (golpes, pegadas, randori ou chão) e diferença de peso do parceiro. O ukemi sempre abre a sessão; disputa de pegada e randori ocupam parcelas conforme o foco; um catálogo de 17 golpes das famílias te, ashi, koshi e sutemi é selecionado cobrindo famílias primeiro e preenchendo os minutos restantes por adequação de dificuldade, com golpes de sacrifício despriorizados contra parceiros muito mais pesados ou leves. Reporta golpes treinados, rounds de randori de 4 minutos, minutos de ukemi e cobertura de famílias. O herói desenha cada item como arco de golpe sobre o tatame.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, determinística)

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

## Como rodar

```console
./bin/ara1759 serve        # http://127.0.0.1:17590
./bin/ara1759 plan exemplo/judo.json
./bin/ara1759 grafico assets/grafico.svg
make check
```

Só local: o servidor escuta em `127.0.0.1:17590`. Sem rede, sem telemetria, sem dependências — só a biblioteca padrão de Rust. A interface web é trilíngue completa (seletor EN/PT/ES, preferência salva no navegador, inglês padrão).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1759","porta":17590}` · `GET /api/demo` · `POST /api/plan` com o JSON de exemplo.

## Testes

`make check` roda a suíte de testes (incluindo cobertura trilíngue de UI/READMEs), regenera o gráfico e confere byte a byte, e roda a demo e o comando principal no exemplo incluído.

## Privacidade

Tudo roda na sua máquina. Seus dados nunca saem de `127.0.0.1`; a única preferência guardada é o idioma da interface no localStorage.

## Limites honestos

Um caderno não ensina kuzushi, timing nem queda segura — treine com sensei qualificado, bata claro e respeite o parceiro. As notas de dificuldade são heurísticas didáticas. É ajuda de planejamento, não orientação médica nem de treinador.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
