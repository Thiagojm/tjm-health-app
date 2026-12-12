# Prontuário pessoal de saúde

Esta pasta guarda um prontuário pessoal de saúde em arquivos Markdown e CSV. Ela foi criada pelo app de prontuário e é mantida pelo **seu** agente de IA (por exemplo, o Claude Desktop, aba Code), que segue as regras de [`AGENTS.md`](AGENTS.md). O app só mostra os dados; quem escreve é o agente, sempre depois do seu OK.

> Este prontuário e as análises feitas por IA **não substituem avaliação médica**. Discuta qualquer achado com o seu médico.

## Como usar

1. Abra esta pasta no seu agente de IA com acesso a arquivos.
2. **Entrevista:** peça "vamos preencher o meu prontuário". O agente faz perguntas em blocos curtos e mostra um resumo antes de salvar.
3. **Importar exames:** coloque o PDF ou a foto do laudo em `inbox/` (ou arraste para o app) e peça "importar o exame da inbox". O agente transcreve os valores literalmente, mostra um resumo e só salva depois do seu OK.
4. **Análise:** peça "analise os meus exames". A análise fica em `people/<id>/analyses/` e as sugestões aparecem em `actions.csv`.

O app tem botões que copiam esses pedidos já prontos.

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
