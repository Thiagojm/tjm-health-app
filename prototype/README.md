# tjm-health — Prontuário pessoal

Prontuário pessoal de saúde em Markdown + CSV, versionado em git **apenas localmente**, mantido com a ajuda de um agente de IA (Claude Code), que segue as regras de [`CLAUDE.md`](CLAUDE.md).

- Design: [`docs/specs/2026-12-05-personal-health-record-design.md`](docs/specs/2026-12-05-personal-health-record-design.md)
- Plano e estado de execução: [`docs/plans/2026-12-05-personal-health-record-plan.md`](docs/plans/2026-12-05-personal-health-record-plan.md)
- Handoff original: [`docs/HANDOFF-prontuario-pessoal.md`](docs/HANDOFF-prontuario-pessoal.md)

## Estrutura

| Caminho | Conteúdo |
|---------|----------|
| `people/<id>/` | Todos os dados clínicos de uma pessoa (autocontido) |
| `people/<id>/00-…07-*.md` | Resumo clínico, dados pessoais, antecedentes, medicações, alergias/vacinas, hábitos, medidas |
| `people/<id>/timeline.md` | Eventos de saúde em ordem cronológica, com links |
| `people/<id>/measurements.csv` | Peso, PA, FC etc. (uma linha por medida) |
| `people/<id>/exams/labs/` | Um `.md` por coleta + `lab-results.csv` (uma linha por analito por coleta) |
| `people/<id>/exams/imaging/`, `exams/other/`, `visits/` | Exames de imagem, outros exames, consultas |
| `people/<id>/attachments/` | Originais (PDF/imagem), nunca editados |
| `reference/` | Lista canônica de analitos e de métricas |
| `templates/` | Modelos de eventos e esqueleto de pessoa (`templates/person/`) |
| `inbox/` | Onde soltar laudos novos (fora do git) |
| `tools/validate/` | Validador em Go |

## Convenções

- Datas `YYYY-MM-DD`. Eventos: `YYYY-MM-DD_<descricao-kebab>.md`; anexos com o mesmo prefixo.
- Estrutura (pastas, chaves, colunas, ids) em inglês; conteúdo em pt-BR.
- Valores e unidades transcritos literalmente do laudo; dado ausente `—`; leitura duvidosa `(?)`.
- Frontmatter obrigatório nos eventos: `type`, `date`, `title`.
- Esquemas completos dos CSVs: seções 4.5–4.7 da spec.

## Uso

- **Importar um laudo:** coloque o PDF/foto em `inbox/` e peça ao agente: "importar o exame da inbox para thiago". Ele mostra um resumo e só commita após o seu OK.
- **Nova pessoa:** copie `templates/person/` para `people/<novo-id>/`.
- **Validar:**

  ```powershell
  go run ./tools/validate
  ```

  Exit 0 = ok; 1 = violações listadas como `arquivo:linha: mensagem`. Filtro: `-person thiago`. Testes: `go test ./...`.

## Riscos aceitos

- **Sem backup** e **sem criptografia**: os dados existem só neste disco, em texto puro. A perda do disco perde tudo. Recomenda-se rever isso ao fim da importação dos exames (Fase 3).
- O conteúdo lido pelo agente é processado pelo provedor do modelo durante as sessões.
