# Prontuário pessoal de saúde

Esta pasta guarda um prontuário pessoal de saúde em arquivos Markdown e CSV. Ela foi criada pelo app de prontuário e é mantida pelo **seu** agente de IA (por exemplo, o Claude Desktop, aba Code), que segue as regras de [`AGENTS.md`](AGENTS.md). O app só mostra os dados; quem escreve é o agente, sempre depois do seu OK.

> Este prontuário e as análises feitas por IA **não substituem avaliação médica**. Discuta qualquer achado com o seu médico.

## Como usar

Abra esta pasta no seu agente de IA com acesso a arquivos e fale com ele em frases curtas, do seu jeito. Se não souber por onde começar, pergunte: "o que faço agora?".

| Para | Diga ao agente |
|------|----------------|
| Preencher o prontuário | "vamos fazer a entrevista" |
| Registrar laudos novos (coloque o PDF ou a foto em `inbox/`, ou arraste para o app) | "importe meus exames" |
| Entender resultados e tendências | "analise meus exames" |
| Perguntar sobre um sintoma, remédio ou outro assunto | "quero tirar uma dúvida" |
| Registrar uma consulta ou medidas feitas em casa | "registre minha consulta", "registre minhas medidas" |
| Saber que exames, vacinas e consultas fazer | "atualize minhas recomendações" |
| Preparar a próxima consulta | "prepare minha consulta", "atualize meu resumo de saúde" |
| Resolver problemas que o app encontrou nos arquivos | "corrija os arquivos" |

O agente mostra um resumo do que fez e espera o seu OK para concluir. O passo a passo de cada tarefa fica em `.agents/skills/` e é atualizado pelo app.

## Estrutura

| Caminho | Conteúdo |
|---------|----------|
| `people/<id>/` | Todos os dados de uma pessoa |
| `people/<id>/00-…07-*.md` | Resumo clínico, dados pessoais, antecedentes, medicações, alergias e vacinas, hábitos, medidas |
| `people/<id>/timeline.md` | Eventos de saúde em ordem cronológica |
| `people/<id>/exams/`, `visits/` | Exames (laboratoriais, de imagem, outros) e consultas |
| `people/<id>/exams/labs/lab-results.csv` | Uma linha por analito por coleta |
| `people/<id>/measurements.csv` | Peso, pressão arterial, frequência cardíaca etc. |
| `people/<id>/problems.csv` | Problemas ativos e achados em acompanhamento |
| `people/<id>/actions.csv` | Pendências e sugestões (exames, consultas, rastreamentos) |
| `people/<id>/analyses/` | Análises feitas pelo agente de IA |
| `people/<id>/attachments/` | Laudos originais, nunca editados |
| `reference/` | Lista de analitos e de medidas |
| `templates/` | Modelos usados pelo agente |
| `inbox/` | Onde deixar laudos novos |
| `.agents/skills/` | Instruções de cada tarefa para o agente, atualizadas pelo app |
| `.health/` | Configuração do app, validador e referência do formato |

O formato completo dos arquivos está em [`.health/docs/format.md`](.health/docs/format.md).

## Validar

Na raiz da pasta:

```
./.health/bin/hr-validate.exe     (Windows)
./.health/bin/hr-validate         (Linux)
```

Exit 0 = tudo certo; 1 = problemas listados como `arquivo:linha: mensagem`.

## Privacidade

- Tudo fica neste computador, em texto puro, sem criptografia. Faça backup desta pasta.
- O que o agente de IA lê é processado pelo provedor do modelo durante as conversas.
- O app não envia dados para lugar nenhum; ele só verifica se há atualizações (pode ser desligado).
