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

> Os prompts devem ser iguais e serão atualizados junto com o app em novas versões, e ter a versão em português e ingles.

**O que é:** um guia passo a passo dentro do app em que o usuário só copia cada pedido pronto e cola no agente, na ordem certa, sem precisar escrever nada. Os pedidos são iguais para todos os usuários, vêm junto com o app, são atualizados a cada nova versão e existem em português e em inglês.

**Por que:** o usuário leigo não sabe o que pedir ao agente. Hoje já existem três pedidos prontos, mas o fluxo completo (primeira entrevista, importar exames, análise, uso do dia a dia) não está guiado. Pedidos iguais e versionados também garantem que o texto colado e as regras do agente (`AGENTS.md`) mudem juntos.

**Como está hoje:**

- `method/locales/pt-BR/prompts.toml` tem três pedidos: `interview`, `import_inbox` e `analysis`, com `{{name}}` e `{{person}}` substituídos pela pessoa selecionada.
- O Rust lê esse arquivo em `crates/hr-core/src/method.rs` (`prompts()`), exposto pelo comando `prompts` (`app/src-tauri/src/commands.rs` → `ops::prompts`).
- A aba "Primeiros passos" (`app/src/lib/components/FirstSteps.svelte`) mostra como abrir a pasta no agente e lista os pedidos com o botão "Copiar pedido".
- Os pedidos apontam para seções do `AGENTS.md` (Interview, Ingesting a report, Analysis), geradas a partir de `method/rules/core.md`.
- O `prompts.toml` já é embutido no binário (`method.rs`), então os pedidos já são iguais para todos e já mudam com cada versão do app. Falta: o inglês (item 1) e mostrar ao usuário a versão dos pedidos.

**Esboço de implementação:**

- Versionamento: um campo `version` no topo do `prompts.toml`, mostrado no guia ("pedidos da versão X"). Quando o app atualizar e os pedidos mudarem, a tela de upgrade (`Upgrade.svelte`) avisa que há pedidos novos ou alterados. Os pedidos continuam só no app (não são copiados para a pasta do registro), para nunca ficarem desatualizados.
- Idiomas: um `prompts.toml` por locale (`method/locales/pt-BR/`, `method/locales/en/`), com as mesmas chaves; um teste garante que os dois têm os mesmos pedidos. O pedido segue o idioma do registro, porque é a língua da conversa com o agente.

- Ampliar o `prompts.toml` com mais campos por pedido: `step` (ordem), `when` (quando usar, em uma linha), `before` (o que fazer antes, por exemplo "coloque os PDFs na Inbox") e `expect` (o que o agente vai devolver, por exemplo "um resumo para você aprovar"). Atualizar a struct `Prompt` em `method.rs` e o tipo em `app/src/lib/api.ts`.
- Novos pedidos padronizados, por exemplo: continuar a entrevista de onde parou, revisar e atualizar o resumo clínico, preparar perguntas para uma consulta, registrar uma consulta, registrar medidas (peso, pressão), validar e corrigir erros do validador.
- Transformar `FirstSteps.svelte` num guia em etapas: cada etapa com o pedido, o botão de copiar e um "feito" para marcar (guardado no `AppState` por pasta e pessoa, sem escrever no registro).
- Mostrar o pedido certo no lugar certo: na aba Inbox, botão "Copiar pedido de importação" quando houver arquivos; na Visão geral, sugerir a análise quando houver exames novos.
- Garantir que cada pedido tenha uma seção correspondente em `method/rules/core.md`, para que o texto colado e as regras do agente não se desencontrem. Um teste pode checar que toda seção citada nos pedidos existe no `AGENTS.md` gerado.
## 3. Melhorar a criação de usuário (dicas e wizard para contas novas)

> Melhorar a criação de usuário, está confusa, com tips e talvez um wizard

> Ter um wizard para contas novas, com o passo a passo e sugestão de prompts para ir colando no agente para fazer o prontuário inicial.

**O que é:** deixar mais claro o fluxo de criar o registro e a primeira pessoa, e o de adicionar pessoas depois, com dicas em cada campo. Para contas novas, um wizard que continua depois da criação da pasta: passo a passo, com os pedidos sugeridos para ir colando no agente até montar o prontuário inicial.

**Por que:** a criação hoje está confusa, e quem acabou de criar o registro fica com uma pasta vazia sem saber o que fazer em seguida.

**Como está hoje:**

- Criação do registro: `app/src/lib/components/CreateWizard.svelte`, em 5 passos: (1) onde guardar e nome da pasta, (2) primeira pessoa (nome e id), (3) idioma e perfil, (4) git, (5) resumo. Depois vem a tela de relatório (`ReportView`).
- Adicionar pessoa depois: bloco "Adicionar pessoa" em `app/src/lib/components/Settings.svelte`, só com Nome e Id, que gera um plano (`api.planAddPerson` → `ops::plan_add_person`) e regenera o `AGENTS.md`.
- Pontos que podem confundir (a confirmar com o uso):
  - o "Id" aparece como campo técnico ("nome da pasta em people/"), sem explicar para que serve;
  - escolher "onde guardar" sem saber o que será criado ali, e o aviso de pasta sincronizada (OneDrive, Dropbox) só aparece depois;
  - o perfil (leigo ou profissional de saúde) e o git são decisões técnicas sem explicação do impacto;
  - "Adicionar pessoa" fica escondido em Configurações e não tem nenhum guia;
  - depois de criar, não há um caminho claro para o próximo passo (abrir no agente e começar a entrevista). Hoje o app só leva para "Primeiros passos" quando a pessoa ainda não tem dados (`Shell.svelte`).

**Esboço de implementação:**

- Dicas: um componente `Tip.svelte` (ícone "?" com explicação curta) usado em cada campo do `CreateWizard` e de `Settings`. Exemplos: por que o id existe e que ele não muda; o que muda entre perfil leigo e profissional; o que o git faz e que é opcional; por que não usar pasta sincronizada.
- Wizard:
  - Esconder o id por padrão: gerar automaticamente pelo nome (`api.suggestId`, já existe) e mostrar só em "Opções avançadas".
  - Sugerir um local padrão (por exemplo, Documentos) para o passo 1, e mostrar a árvore que será criada.
  - Deixar git como "avançado", com o padrão atual.
  - Depois de "Criar registro", em vez de parar no relatório, o wizard continua com a montagem do prontuário inicial, uma etapa por tela:
    1. abrir a pasta no agente (Claude Desktop, aba Code, ou outro), com o botão "Abrir pasta";
    2. copiar o pedido de entrevista (dados pessoais, antecedentes, família, medicações, alergias e vacinas, hábitos), dividido por bloco para não virar uma conversa longa demais;
    3. colocar os laudos antigos na Inbox e copiar o pedido de importação;
    4. copiar o pedido da primeira análise.
  - Cada etapa mostra se já foi feita olhando a própria pasta (por exemplo, `01-personal-data.md` preenchido, exames em `lab-results.csv`, Inbox vazia, uma análise em `analyses/`), sem o app escrever no registro. O usuário pode sair e voltar; o wizard retoma de onde parou.
  - Os pedidos são os mesmos do item 2 (`prompts.toml`); o wizard é só um caminho guiado por eles.
- Adicionar pessoa: tirar de Configurações e criar um botão "Adicionar pessoa" junto do seletor de pessoa em `Shell.svelte`, abrindo um mini-wizard (nome → confirmação → o mesmo passo a passo do prontuário inicial para a nova pessoa), reaproveitando `planAddPerson`.
- Extrair o formulário de pessoa (nome + id com validação `^[a-z0-9-]+$`) num componente único, usado pelo `CreateWizard` e pelo novo fluxo, para não ter duas versões.
- Os textos novos já entram pelo esquema de idiomas do item 1.

## 4. Abas de recomendações

> - Uma aba no app com recomendações genéricas de saúde (pela idade, sexo)
> - Uma aba com recomendações específicas, levando em conta todo histórico, antecedentes e exames
> - Uma aba de recomendações urgentes
> - Uma aba de recomendações de checkup (levando em conta idade, sexo, e todo historico)
>
> Os prompts para essas abas devem fazer pesquisas sobre essas recomendações em fontes confiáveis e atualizadas de medicina, levando em conta as principais especialidades e também se tiver especialidades relacionadas às doenças ou antecedentes do usuário.

**O que é:** quatro abas no app: recomendações genéricas (idade e sexo), específicas (todo o histórico, antecedentes e exames), urgentes e de checkup (idade, sexo e todo o histórico). Cada aba tem o seu pedido pronto; o agente pesquisa em fontes médicas confiáveis e atualizadas, considerando as principais especialidades e as especialidades ligadas às doenças ou antecedentes da pessoa, e grava o resultado na pasta para o app mostrar.

**Por que:** transformar o prontuário em orientação prática, com base em diretrizes atuais e não só no que o modelo já sabe.

**Como está hoje:**

- O app não tem IA e só lê a pasta. Quem pesquisa e escreve é o agente.
- Já existe uma base parecida: o pedido de análise grava `people/<id>/analyses/AAAA-MM-DD_<tema>.md` e registra cada sugestão em `actions.csv` com `origin = ai` (regras em `method/rules/core.md`, seções Analysis e Problems and actions). A Visão geral (`Overview.svelte`) já lista as pendências de `actions.csv`.
- O perfil leigo (`method/rules/profile-lay.md`) já manda o agente avisar na hora quando um laudo marca um valor como crítico.

**Esboço de implementação:**

- Pedidos: quatro novos pedidos em `prompts.toml` (um por aba), iguais para todos e em pt-BR e inglês (item 2). Cada um diz quais dados usar, que fontes procurar e em que formato gravar.
- Regras do agente: uma seção nova em `method/rules/core.md` (por exemplo, "Recommendations") com o que conta como fonte confiável, a obrigação de citar fonte e data, a lista de especialidades a considerar (as principais mais as ligadas a `problems.csv` e aos antecedentes) e a separação entre fato registrado e recomendação.
- Onde gravar: um formato fixo que o app consiga ler e o validador consiga checar. Opções: reaproveitar `actions.csv` com uma coluna nova de tipo de recomendação, ou um arquivo novo por pessoa (por exemplo, `recommendations.csv`). Arquivo ou coluna nova exige aumentar o `schema_version`, uma migração (`crates/hr-core/src/upgrade.rs`) e regras novas no validador (`validate.rs`).
- App: as abas em `Shell.svelte` lendo esse arquivo pelo `dashboard.rs`, com o aviso fixo de "gerado por IA, não substitui avaliação médica" (como o `AI_BANNER` das análises).
- Mudar o status de um item (feito, agendado) continua sendo do agente com o OK do usuário, porque o app não escreve em `people/` (spec §4.8).

**Sugestões em aberto** (ainda não decididas; Thiago está entre três e quatro abas):

- Juntar "genéricas" e "checkup" numa aba só, "Prevenção e checkup", com o básico pela idade e sexo ajustado pelo histórico, porque as duas se sobrepõem.
- "Urgentes" como alerta automático em vez de aba: o app avisa quando entra um exame muito alterado, com a orientação clara de procurar atendimento. Observação: hoje `lab-results.csv` só tem `H`, `L` e `A` em `flag`, sem um nível "crítico", então isso pediria um campo novo ou uma marcação feita pelo agente.
- Fonte e motivo em cada item: qual dado do histórico motivou a recomendação, em qual diretriz se baseia (por exemplo, USPSTF, Ministério da Saúde, sociedades como SBC e SBD) e de quando é a diretriz.
- Resposta em formato fixo, para o app mostrar tudo igual e permitir acompanhar cada item. A sugestão original era JSON; como o agente grava arquivos, isso vira o formato fixo de arquivo descrito acima.
- Privacidade: na pesquisa na web, o agente manda só o perfil (idade, sexo, doenças) e não o histórico inteiro.

## 5. Aba de laudos de exames de imagem

> Ter uma aba de laudo de exames de imagem (acho que não temos ainda)

**O que é:** uma aba só para exames de imagem (ultrassom, raio-X, tomografia, ressonância etc.), com a lista dos laudos e acesso rápido a cada um.

**Por que:** hoje os laudos de imagem ficam misturados na linha do tempo; a aba "Exames" mostra só exames laboratoriais.

**Como está hoje (conferido no código):**

- Não existe aba de imagem. As abas são Visão geral, Exames, Medidas, Linha do tempo, Inbox, Primeiros passos, Configurações e Sobre (`Shell.svelte`). "Exames" (`Labs.svelte`) usa só `lab-results.csv`.
- Os laudos de imagem já são registrados pelo agente em `people/<id>/exams/imaging/AAAA-MM-DD_*.md`, a partir de `templates/imaging.md` (seções Técnica, Achados principais, Conclusão, Medidas relevantes, Comparação com exame anterior), com o PDF original em `attachments/`.
- No app eles aparecem só na Linha do tempo (`Timeline.svelte`), com o selo "imagem", e abrem pelo `DocumentView` com o anexo.

**Esboço de implementação:**

- Nova aba "Imagem" em `Shell.svelte`, com um componente `Imaging.svelte` que lista os eventos de tipo `imaging` (já carregados pelo `dashboard.rs`), do mais recente para o mais antigo, com data, título, prestador e o trecho da Conclusão.
- Filtro por região ou modalidade, usando `tags` do frontmatter ou o nome do arquivo (`modalidade-regiao`).
- Ao abrir um laudo, mostrar lado a lado o laudo anterior da mesma região, para facilitar a comparação.
- Não precisa de mudança de schema: os dados já existem. Se quiser filtros confiáveis, dá para tornar `modality` e `region` campos do frontmatter no template, o que aí sim pede regra nova no validador.

---

*Mais ideias serão acrescentadas a este arquivo.*
