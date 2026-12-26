# Formato dos dados (schema v4)

Referência completa do formato desta pasta, para agentes de IA e para pessoas. Estrutura (pastas, chaves, colunas, ids) em inglês; conteúdo em português.

## Convenções gerais

- Datas `YYYY-MM-DD`.
- Arquivos de evento: `YYYY-MM-DD_<descricao-kebab>.md`, descrição em ASCII minúsculo com hífens (por exemplo `lab-check-up`, `us-abdomen`, `cardiologia`). Mesma data e descrição: sufixos `-2`, `-3`.
- Anexos com o mesmo prefixo do `.md` que os cita (`2026-11-15_lab-check-up.pdf`; várias páginas: `-1.jpg`, `-2.jpg`).
- CSV: UTF-8, separado por vírgula, aspas no padrão RFC 4180, fim de linha LF, cabeçalho obrigatório e exato.
- Dado ausente: `—` no Markdown, vazio no CSV. Leitura duvidosa: `(?)`.
- Id de pessoa (pasta em `people/`): ASCII minúsculo com hífens.

## Eventos

Pastas por pessoa e o `type` exigido:

| Pasta | `type` |
|-------|--------|
| `exams/labs/` | `lab` |
| `exams/imaging/` | `imaging` |
| `exams/other/` | `other-exam` |
| `visits/` | `visit` |
| `analyses/` | `analysis` |
| `questions/` | `question` |

Frontmatter:

```yaml
---
type: lab                 # obrigatório, igual ao da pasta
date: 2026-11-15          # obrigatório, igual ao prefixo do nome do arquivo
title: Check-up anual     # obrigatório
provider: Laboratório X   # opcional
requested_by: Dr(a). Y    # opcional
attachments:              # opcional; caminhos relativos à pasta da pessoa, devem existir
  - attachments/2026-11-15_lab-check-up.pdf
tags: [check-up]          # opcional
---
```

Só são aceitos pares `chave: valor`, listas `[a, b]` e listas `- item`. Análises aceitam também `scope` (lista das áreas cobertas), `generated_by` (agente/modelo) e `kind` (`prevention` ou `specific`, nas recomendações). Dúvidas aceitam também `generated_by`.

## `exams/labs/lab-results.csv`

```
date,analyte_id,analyte_label,value,unit,ref_low,ref_high,ref_text,flag,value_converted,unit_converted,lab,source_file,notes
```

| Coluna | Regra |
|--------|-------|
| `date` | Obrigatória, data válida, igual à data do `source_file`. |
| `analyte_id` | Obrigatório, existe em `reference/analytes.csv`. |
| `analyte_label` | Obrigatório, nome exatamente como no laudo. |
| `value` | Obrigatório: número, forma com comparador (`<0.5`) ou texto qualitativo (`Não reagente`), sempre como no laudo, exceto a normalização numérica descrita no `AGENTS.md`. Não pode conter `(?)`; vazio só quando `notes` começa com `(?)`. |
| `unit` | Unidade do laudo; vazia para valores sem unidade. |
| `ref_low`, `ref_high` | Números, quando o laudo os informa. |
| `ref_text` | Texto da referência quando não cabe em limites. |
| `flag` | `H`, `L`, `A` (qualitativo alterado) ou vazio. |
| `value_converted`, `unit_converted` | Conversão opcional; ambos preenchidos ou ambos vazios. |
| `lab` | Laboratório. |
| `source_file` | Obrigatório; caminho relativo à pasta da pessoa; deve existir. |
| `notes` | Texto livre. |

Chave única: (`date`, `analyte_id`, `source_file`). Linhas ordenadas por `date` e depois `analyte_id`.

## `measurements.csv`

```
date,metric,value,unit,context,source,notes
```

`date` válida; `metric` existe em `reference/metrics.csv`; `value` numérico. Chave única: (`date`, `metric`, `context`).

## `problems.csv`

```
id,title,kind,status,since,resolved,source,notes
```

| Coluna | Regra |
|--------|-------|
| `id` | Obrigatório, `^[a-z0-9-]+$`, único no arquivo. |
| `title` | Obrigatório. |
| `kind` | `problem` ou `finding`. |
| `status` | `active`, `monitoring` ou `resolved`. |
| `since`, `resolved` | Vazio, `YYYY`, `YYYY-MM` ou `YYYY-MM-DD`. `resolved` é obrigatório quando `status` = `resolved` e vazio nos outros casos. |
| `source` | Vazio ou caminho relativo à pasta da pessoa, que deve existir. |
| `notes` | Texto livre. |

## `actions.csv`

```
id,created,action,category,priority,due,status,origin,source,problem_id,notes
```

| Coluna | Regra |
|--------|-------|
| `id` | Obrigatório, `^[a-z0-9-]+$`, único no arquivo. |
| `created` | Obrigatório, `YYYY-MM-DD`. |
| `action` | Obrigatório, no imperativo. |
| `category` | `screening`, `exam`, `visit`, `medication`, `lifestyle` ou `other`. |
| `priority` | `urgent` (só para achados urgentes), `high`, `medium` ou `low`. |
| `due` | Vazio, `YYYY-MM` ou `YYYY-MM-DD`. |
| `status` | `open`, `done` ou `dismissed`. Só muda com a confirmação do usuário. |
| `origin` | `ai` (sugerida em uma análise ou em uma dúvida, ou achado urgente de um laudo), `user` ou `clinician` (pedida em consulta). |
| `source` | Caminho que deve existir. Obrigatório quando `origin` = `ai`, e então aponta para `analyses/`, `exams/` ou `questions/` (`questions/` desde o schema v3). |
| `problem_id` | Vazio ou um `id` de `problems.csv`. |
| `notes` | Texto livre (nível de evidência ou diretriz, nas sugestões da IA; ver abaixo). |

Notas das ações com `origin` = `ai`, exceto achados urgentes: uma linha, campos separados por ` | `, com estes rótulos exatos, que o app lê: `Assunto: … | Por quê: … | Como: … | Dados: … | Fonte: …`. `Assunto`, `Por quê` e `Fonte` são obrigatórios; `Como` e `Dados` são omitidos quando vazios. Nenhum campo contém ` | `. O validador não confere este formato, e notas antigas continuam válidas.

## `analyses/YYYY-MM-DD_<tema>.md`

Seções do modelo `templates/analysis.md`: `## Fatos registrados` (datas, valores e links para as fontes), `## Interpretação`, `## Sugestões` (cada uma também em `actions.csv`), `## Fontes e nível de evidência` e a linha fixa de aviso.

Recomendações são análises com `kind` no frontmatter: `kind: prevention` em `YYYY-MM-DD_prevention.md` (rastreamento, vacinas e check-up) e `kind: specific` em `YYYY-MM-DD_specific.md` (acompanhamento por especialidade). Outro valor de `kind` é uma violação. Seguem o modelo `templates/recommendations.md`: primeiro a parte para ler (`## Resumo`, `## Por assunto` com um `### <Assunto>` por assunto, `## Sem ação por enquanto`), depois a parte técnica (`## Detalhes técnicos`, `## O que mudou desde a última`, `## Fontes e nível de evidência`). O app lê `## Resumo` e `## Por assunto`: não mude esses títulos.

## `questions/YYYY-MM-DD_<tema>.md`

Dúvidas de saúde respondidas por um agente de IA, um arquivo por assunto (schema v3). Seções do modelo `templates/question.md`: `## Pergunta`, `## Contexto do prontuário usado`, `## Resposta`, `## Sinais de alerta — quando procurar atendimento`, `## Próximos passos` (ids criados em `actions.csv` ou `problems.csv` após aprovação), `## Fontes e nível de evidência` e a linha fixa de aviso. Um retorno ao mesmo assunto acrescenta uma seção datada ao mesmo arquivo.

## `health-summary.md`

Resumo opcional do prontuário para levar a uma consulta ou entregar em uma emergência, escrito por um agente de IA a partir de `templates/health-summary.md` (schema v4). O frontmatter exige `type: health-summary`, `title` e `date` (o dia da última atualização, nunca no futuro). Duas partes: `## Emergência` (identificação, contatos, alergias, medicações em uso, condições críticas, dispositivos implantados, diretivas e doação de órgãos) e `## Para a consulta` (problemas ativos, antecedentes pessoais e familiares, exames recentes, vacinas, hábitos, pendências). Cada atualização reescreve o arquivo inteiro.

`01-personal-data.md` guarda os campos de emergência que o resumo usa: tipo sanguíneo, contato de emergência, dispositivos implantados, plano de saúde, diretivas antecipadas e doação de órgãos.

## `timeline.md`

Uma linha por evento, em ordem cronológica: `- YYYY-MM-DD — tipo — título — [arquivo](caminho)`.

## Tabelas de referência

`reference/analytes.csv` (`id,label_pt,synonyms,default_unit,panel,loinc`) e `reference/metrics.csv` (`id,label_pt,default_unit`): `id` em `^[a-z0-9_]+$`, único; `synonyms` separados por `|`; `loinc` só quando o código é certo.

## Validação

`./.health/bin/hr-validate[.exe] [-person <id>]` na raiz. Exit 0 = válido; 1 = violações (`arquivo:linha: mensagem`); 2 = não foi possível validar.
