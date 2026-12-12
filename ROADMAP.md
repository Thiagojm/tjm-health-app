# Roadmap

Ideias de features para as próximas versões. Cada item diz o que é, por que, e um esboço de implementação com base no código atual. Nada aqui está implementado; o plano de execução das fases em andamento continua em [`docs/plans/2026-12-12-desktop-app-plan.md`](docs/plans/2026-12-12-desktop-app-plan.md).

## 1. Duas línguas (português e inglês), com troca dentro do app

> Colocar 2 linguas, português e inglês, com forma de mudar dentro do app.

**O que é:** a interface do app em português e em inglês, com um seletor de idioma dentro do próprio app (na tela inicial e em Configurações), sem precisar reinstalar.

**Por que:** hoje o app é só pt-BR. A spec já previa isso como fora de escopo da v1, mas com a estrutura pronta (spec §4.3, "i18n readiness").

**Como está hoje:**

- Os textos da interface estão escritos direto nos componentes Svelte (`app/src/lib/components/*.svelte`, `app/src/routes/+page.svelte`) e alguns em `app/src/lib/text.ts` (avisos, rótulos de perfil, status, categorias, painéis de exame).
- Datas e números usam formato brasileiro fixo: `brDate()` em `text.ts` e `toLocaleString("pt-BR")` em `app/src/lib/charts.ts`.
- O conteúdo do registro tem um idioma próprio, guardado em `.health/config.toml` (`record.language`, `country`, `number_format`). Os templates, o guia `README.md`, o `format.md` e os pedidos prontos vêm de `method/locales/<idioma>/`; só existe `method/locales/pt-BR/`. O `AGENTS.md` é em inglês e diz ao agente em que idioma conversar.
- No assistente de criação, "Idioma" e "País" aparecem desabilitados (`CreateWizard.svelte`, passo 3).

**Duas coisas diferentes a separar:**

1. **Idioma da interface** (preferência do app, por computador). Pode ser trocado a qualquer momento.
2. **Idioma do registro** (conteúdo da pasta: templates, guia, pedidos, idioma da conversa com o agente). Escolhido na criação; trocar depois mexe em arquivos gerenciados e passa pelo fluxo de upgrade.

**Esboço de implementação:**

- Interface:
  - Criar `app/src/lib/i18n/` com `pt-BR.ts` e `en.ts` (mesmas chaves) e uma função `t(chave)` reativa (um store/rune Svelte com o idioma atual). Mover para lá os textos de `text.ts` e os textos fixos de cada componente.
  - Guardar a escolha em `AppState` (`app/src-tauri/src/appstate.rs`, campo novo `ui_language`, padrão pelo idioma do sistema) com um comando Tauri para ler e salvar, ao lado de `accept_notices`.
  - Seletor de idioma em `Home.svelte`/`Notices.svelte` (antes do primeiro uso) e em `Settings.svelte`.
  - Trocar `brDate()` e o `toLocaleString` dos gráficos por formatação pelo idioma atual.
  - Erros vindos do Rust (`errorText` em `api.ts`): mapear códigos para textos no frontend em vez de exibir a mensagem crua.
- Registro:
  - Adicionar `method/locales/en/` com `templates/`, `README.md`, `format.md` e `prompts.toml` traduzidos.
  - Habilitar "Idioma" e "País" no `CreateWizard.svelte` (país define `number_format`, já tratado por `method/rules/locale-*.md`).
  - Opcional: permitir trocar o idioma do registro em Configurações, gerando um plano pelo mesmo caminho de `plan_settings` (`app/src-tauri/src/ops.rs`, `crates/hr-core/src/plan.rs`), com prévia.
  - Os rótulos dos analitos (`reference/analytes.csv`) continuam como estão; colocar colunas de rótulo por idioma exigiria migração de schema (spec §4.3).
- Testes: golden files de `AGENTS.md`/método para `en` em `crates/hr-core/tests/`; teste que garante que `pt-BR.ts` e `en.ts` têm as mesmas chaves.

## 2. Padronizar os pedidos para o agente (guia básico de copiar e colar)

> Ver alguma forma de padronizar os prompts para o usuário seguir um guia básico (apenas copiar e colar para o agente)

**O que é:** um guia passo a passo dentro do app em que o usuário só copia cada pedido pronto e cola no agente, na ordem certa, sem precisar escrever nada.

**Por que:** o usuário leigo não sabe o que pedir ao agente. Hoje já existem três pedidos prontos, mas o fluxo completo (primeira entrevista, importar exames, análise, uso do dia a dia) não está guiado.

**Como está hoje:**

- `method/locales/pt-BR/prompts.toml` tem três pedidos: `interview`, `import_inbox` e `analysis`, com `{{name}}` e `{{person}}` substituídos pela pessoa selecionada.
- O Rust lê esse arquivo em `crates/hr-core/src/method.rs` (`prompts()`), exposto pelo comando `prompts` (`app/src-tauri/src/commands.rs` → `ops::prompts`).
- A aba "Primeiros passos" (`app/src/lib/components/FirstSteps.svelte`) mostra como abrir a pasta no agente e lista os pedidos com o botão "Copiar pedido".
- Os pedidos apontam para seções do `AGENTS.md` (Interview, Ingesting a report, Analysis), geradas a partir de `method/rules/core.md`.

**Esboço de implementação:**

- Ampliar o `prompts.toml` com mais campos por pedido: `step` (ordem), `when` (quando usar, em uma linha), `before` (o que fazer antes, por exemplo "coloque os PDFs na Inbox") e `expect` (o que o agente vai devolver, por exemplo "um resumo para você aprovar"). Atualizar a struct `Prompt` em `method.rs` e o tipo em `app/src/lib/api.ts`.
- Novos pedidos padronizados, por exemplo: continuar a entrevista de onde parou, revisar e atualizar o resumo clínico, preparar perguntas para uma consulta, registrar uma consulta, registrar medidas (peso, pressão), validar e corrigir erros do validador.
- Transformar `FirstSteps.svelte` num guia em etapas: cada etapa com o pedido, o botão de copiar e um "feito" para marcar (guardado no `AppState` por pasta e pessoa, sem escrever no registro).
- Mostrar o pedido certo no lugar certo: na aba Inbox, botão "Copiar pedido de importação" quando houver arquivos; na Visão geral, sugerir a análise quando houver exames novos.
- Garantir que cada pedido tenha uma seção correspondente em `method/rules/core.md`, para que o texto colado e as regras do agente não se desencontrem. Um teste pode checar que toda seção citada nos pedidos existe no `AGENTS.md` gerado.
- Os pedidos seguem o idioma do registro (item 1): um `prompts.toml` por locale.

## 3. Melhorar a criação de usuário (dicas e talvez um wizard)

> Melhorar a criação de usuário, está confusa, com tips e talvez um wizard

**O que é:** deixar mais claro o fluxo de criar o registro e a primeira pessoa, e o de adicionar pessoas depois, com dicas em cada campo e um passo a passo mais guiado.

**Por que:** a criação hoje está confusa.

**Como está hoje:**

- Criação do registro: `app/src/lib/components/CreateWizard.svelte`, em 5 passos: (1) onde guardar e nome da pasta, (2) primeira pessoa (nome e id), (3) idioma e perfil, (4) git, (5) resumo. Depois vem a tela de relatório (`ReportView`).
- Adicionar pessoa depois: bloco "Adicionar pessoa" em `app/src/lib/components/Settings.svelte`, só com Nome e Id, que gera um plano (`api.planAddPerson` → `ops::plan_add_person`) e regenera o `AGENTS.md`.
- Pontos que podem confundir (a confirmar com o uso):
  - o "Id" aparece como campo técnico ("nome da pasta em people/"), sem explicar para que serve;
  - escolher "onde guardar" sem saber o que será criado ali, e o aviso de pasta sincronizada (OneDrive, Dropbox) só aparece depois;
  - o perfil (leigo ou profissional de saúde) e o git são decisões técnicas sem explicação do impacto;
  - "Adicionar pessoa" fica escondido em Configurações e não tem nenhum guia;
  - depois de criar, não há um caminho claro para o próximo passo (abrir no agente e começar a entrevista).

**Esboço de implementação:**

- Dicas: um componente `Tip.svelte` (ícone "?" com explicação curta) usado em cada campo do `CreateWizard` e de `Settings`. Exemplos: por que o id existe e que ele não muda; o que muda entre perfil leigo e profissional; o que o git faz e que é opcional; por que não usar pasta sincronizada.
- Wizard:
  - Esconder o id por padrão: gerar automaticamente pelo nome (`api.suggestId`, já existe) e mostrar só em "Opções avançadas".
  - Sugerir um local padrão (por exemplo, Documentos) para o passo 1, e mostrar a árvore que será criada.
  - Deixar git como "avançado", com o padrão atual.
  - Passo final novo, "Próximos passos", que leva direto para o guia de pedidos do item 2 (abrir a pasta no agente e copiar o pedido de entrevista).
- Adicionar pessoa: tirar de Configurações e criar um botão "Adicionar pessoa" junto do seletor de pessoa em `Shell.svelte`, abrindo um mini-wizard (nome → confirmação → pedido de entrevista para a nova pessoa), reaproveitando `planAddPerson`.
- Extrair o formulário de pessoa (nome + id com validação `^[a-z0-9-]+$`) num componente único, usado pelo `CreateWizard` e pelo novo fluxo, para não ter duas versões.
- Os textos novos já entram pelo esquema de idiomas do item 1.

---

*Mais ideias serão acrescentadas a este arquivo.*
