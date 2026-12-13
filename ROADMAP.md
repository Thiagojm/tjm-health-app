# Roadmap

Ideias de features para as próximas versões, com uma análise de viabilidade feita a partir do código atual. Nada aqui está implementado. O plano de execução das fases em andamento continua em [`docs/plans/2026-12-12-desktop-app-plan.md`](docs/plans/2026-12-12-desktop-app-plan.md).

## Como o app funciona (o limite que vale para todas as ideias)

- O app **não tem IA** e **só lê** a pasta do registro. Ele mostra os dados, copia pedidos prontos para a área de transferência e copia arquivos para a Inbox.
- Quem lê laudos, pesquisa e grava os arquivos é o **agente do usuário** (Claude Desktop, Codex etc.), seguindo o `AGENTS.md` que o app gera. O usuário cola o pedido no agente e aprova o que ele grava.
- Consequência: tudo que precisa de "inteligência" (analisar, pesquisar, decidir o que é urgente) acontece **quando o usuário cola um pedido**. O app só pode reagir ao que já está gravado nos arquivos. Ideias como "alerta automático" ou "pesquisa em fontes" precisam caber nesse fluxo.

## Resumo

| # | Ideia | Factível? | Esforço | Depende de |
|---|-------|-----------|---------|------------|
| 1 | Português e inglês, com troca no app | Sim | Médio (interface) + médio (registro em inglês) | Nada; a estrutura de idiomas deve vir antes das telas novas |
| 2 | Pedidos padronizados de copiar e colar, versionados, pt e en | Sim; metade já existe | Pequeno | Item 1 para o inglês |
| 3 | Criação de usuário mais clara + wizard de conta nova | Sim | Médio | Item 2 (os pedidos que o wizard usa) |
| 4 | Recomendações (genéricas, específicas, urgentes, checkup) | Sim, adaptada ao fluxo de copiar e colar | Médio, reaproveitando análises e `actions.csv` | Itens 2 e 3 |
| 5 | Aba de laudos de imagem | Sim; os dados já existem | Pequeno | Nada |

**Sobreposições:**

- **2, 3 e 4 são a mesma peça:** o catálogo de pedidos. O wizard (3) é um caminho guiado pelos pedidos de entrevista e importação; as recomendações (4) são mais pedidos. Fazer o catálogo uma vez, bem feito, serve aos três.
- **Recomendações "genéricas" e "checkup" se sobrepõem:** ambas partem de idade e sexo e ajustam pelo histórico.
- **Recomendações "específicas" e a "Análise" que já existe** fazem quase a mesma coisa: olham o histórico todo e geram sugestões em `actions.csv`.
- **A troca de idioma toca todas as telas,** inclusive as novas. Se as telas novas forem feitas antes da estrutura de idiomas, os textos delas terão de ser refeitos.

## Ordem sugerida

1. **Fase 1 — Base:** estrutura de idiomas na interface (item 1, parte A) e catálogo de pedidos versionado (item 2). Destrava todo o resto e não muda nada visível para quem já usa, a não ser o guia de pedidos melhor.
2. **Fase 2 — Primeira experiência:** wizard de conta nova e dicas na criação (item 3) e aba de imagem (item 5, pequena e independente, pode entrar em qualquer fase).
3. **Fase 3 — Recomendações** (item 4), usando o catálogo e o mesmo padrão de "copiar o pedido para atualizar".
4. **Fase 4 — Inglês completo:** traduzir a interface e criar o registro em inglês (item 1, parte B). Fica por último porque traduz tudo de uma vez, já com as telas novas. Pode subir para a fase 2 se houver usuários de língua inglesa antes.

---

## 1. Duas línguas (português e inglês), com troca dentro do app

> Colocar 2 linguas, português e inglês, com forma de mudar dentro do app.

**Versão prática:** um seletor "Português / English" na tela inicial e em Configurações, que muda a interface na hora. Ao criar um registro novo, o usuário escolhe também o idioma do registro (templates, guia e pedidos para o agente).

**Viabilidade:** factível. A spec já deixou a estrutura pronta para o conteúdo do registro (§4.3); a interface é que tem todos os textos escritos direto no código.

**Ponto de atenção:** há dois idiomas diferentes, e convém separá-los:

- **Idioma da interface:** preferência do app, por computador. Troca a qualquer momento, sem mexer na pasta.
- **Idioma do registro:** o conteúdo da pasta e a língua da conversa com o agente. Escolhido na criação. Trocar depois mexe em arquivos gerenciados e passa pela tela de upgrade, com prévia.
- Limite real: os nomes dos analitos (`reference/analytes.csv`, coluna `label_pt`) são só em português. Um registro em inglês mostraria "Hemoglobina" até uma migração de schema que acrescente rótulos em inglês (esforço grande, pode ficar para depois).

**Esboço técnico:**

- Parte A (fase 1, estrutura):
  - `app/src/lib/i18n/` com `pt-BR.ts` e uma função `t(chave)` reativa. Mover para lá os textos de `app/src/lib/text.ts` e os textos fixos dos componentes (`app/src/lib/components/*.svelte`, `app/src/routes/+page.svelte`).
  - Datas e números pelo idioma atual, no lugar de `brDate()` (`text.ts`) e `toLocaleString("pt-BR")` (`app/src/lib/charts.ts`).
  - Guardar a escolha em `AppState` (`app/src-tauri/src/appstate.rs`, campo `ui_language`, padrão pelo idioma do sistema).
- Parte B (fase 4, inglês):
  - `en.ts` com as mesmas chaves (um teste garante que nenhuma falta) e o seletor em `Home.svelte`, `Notices.svelte` e `Settings.svelte`.
  - `method/locales/en/` com `templates/`, `README.md`, `format.md` e `prompts.toml`; habilitar "Idioma" e "País" no `CreateWizard.svelte` (passo 3, hoje desabilitados).
  - Erros vindos do Rust traduzidos no frontend por código, em vez de exibir a mensagem crua (`errorText` em `app/src/lib/api.ts`).
  - Golden files de `AGENTS.md` para `en` em `crates/hr-core/tests/`.

## 2. Pedidos padronizados (guia de copiar e colar)

> Ver alguma forma de padronizar os prompts para o usuário seguir um guia básico (apenas copiar e colar para o agente)

> Os prompts devem ser iguais e serão atualizados junto com o app em novas versões, e ter a versão em português e ingles.

**Versão prática:** um catálogo de pedidos prontos, iguais para todos, que vem com o app e muda a cada versão. Cada pedido diz quando usar, o que fazer antes e o que o agente vai devolver. O usuário nunca escreve nada: clica em "Copiar" e cola no agente. Quando uma versão nova do app traz pedidos novos ou alterados, o app avisa.

**Viabilidade:** factível, e metade já existe. Os três pedidos atuais (entrevista, importar exames, análise) ficam em `method/locales/pt-BR/prompts.toml`, embutido no binário (`crates/hr-core/src/method.rs`, `prompts()`), então já são iguais para todos e já mudam com cada versão. Falta: mais pedidos, explicação de uso, versão visível e o inglês.

**Ponto de atenção:** o pedido colado e as regras do agente (`AGENTS.md`) precisam andar juntos. Um pedido que cite uma seção que não existe no `AGENTS.md` confunde o agente.

**Esboço técnico:**

- Campos novos por pedido no `prompts.toml`: `step` (ordem), `when` (quando usar), `before` (o que fazer antes, por exemplo "coloque os PDFs na Inbox") e `expect` (o que o agente devolve). Atualizar a struct `Prompt` em `method.rs` e o tipo em `api.ts`.
- `version` no topo do arquivo, mostrada no guia; a tela de upgrade (`Upgrade.svelte`) avisa quando os pedidos mudaram.
- Novos pedidos: continuar a entrevista de onde parou, registrar uma consulta, registrar medidas, preparar perguntas para uma consulta, corrigir erros do validador, e os pedidos de recomendações (item 4).
- O pedido certo no lugar certo: na Inbox, "Copiar pedido de importação" quando houver arquivos; na Visão geral, sugerir análise quando houver exames novos.
- Teste: toda seção do `AGENTS.md` citada num pedido existe no `AGENTS.md` gerado (regras em `method/rules/core.md`).
- Um `prompts.toml` por idioma do registro, com as mesmas chaves.

## 3. Criação de usuário mais clara e wizard de conta nova

> Melhorar a criação de usuário, está confusa, com tips e talvez um wizard

> Ter um wizard para contas novas, com o passo a passo e sugestão de prompts para ir colando no agente para fazer o prontuário inicial.

**Versão prática:** criar o registro em menos decisões técnicas, com uma dica em cada campo. Logo depois, o wizard continua e guia a montagem do prontuário inicial, uma etapa por tela: abrir a pasta no agente → colar o pedido de entrevista → colocar os laudos antigos na Inbox e colar o pedido de importação → colar o pedido da primeira análise. Cada etapa fica marcada como feita sozinha, quando o app vê o resultado na pasta. Adicionar uma pessoa depois usa o mesmo caminho.

**Viabilidade:** factível. O wizard só usa pedidos do item 2 e lê a pasta, o que o app já faz.

**Como está hoje e o que confunde:**

- Criação em `app/src/lib/components/CreateWizard.svelte`, 5 passos: local e nome da pasta, primeira pessoa (nome e id), idioma e perfil, git, resumo. Termina no relatório de instalação, sem caminho claro para o passo seguinte.
- O "Id" aparece como campo técnico ("nome da pasta em people/"); perfil e git são decisões sem explicação do impacto; o aviso de pasta sincronizada só aparece depois de escolher o local.
- "Adicionar pessoa" fica escondido em Configurações (`Settings.svelte`), só com nome e id.
- O app só leva para "Primeiros passos" quando a pessoa não tem nenhum dado (`Shell.svelte`).

**Esboço técnico:**

- Dicas: componente `Tip.svelte` ("?" com explicação curta) em cada campo do `CreateWizard` e de `Settings`.
- Menos decisões: id gerado pelo nome (`api.suggestId`, já existe) e escondido em "Opções avançadas", junto com git; local padrão sugerido (por exemplo, Documentos), com a árvore que será criada.
- Wizard do prontuário inicial: tela nova que abre depois de "Criar registro" e continua aparecendo até ser concluída ou dispensada. O progresso vem dos próprios arquivos, que o `dashboard.rs` já carrega: `01-personal-data.md` preenchido, exames em `lab-results.csv`, Inbox vazia, uma análise em `analyses/`. O app não escreve nada no registro.
- Entrevista dividida por bloco (dados pessoais, antecedentes, família, medicações e alergias, hábitos), para conversas curtas.
- "Adicionar pessoa" vira um botão junto do seletor de pessoa em `Shell.svelte`, com o mesmo wizard, reaproveitando `planAddPerson`. Um componente único para o formulário de pessoa, usado nos dois lugares.

## 4. Recomendações

> - Uma aba no app com recomendações genéricas de saúde (pela idade, sexo)
> - Uma aba com recomendações específicas, levando em conta todo histórico, antecedentes e exames
> - Uma aba de recomendações urgentes
> - Uma aba de recomendações de checkup (levando em conta idade, sexo, e todo historico)
>
> Os prompts para essas abas devem fazer pesquisas sobre essas recomendações em fontes confiáveis e atualizadas de medicina, levando em conta as principais especialidades e também se tiver especialidades relacionadas às doenças ou antecedentes do usuário.

**Versão prática (proposta):** uma aba **"Recomendações"** com três blocos, no lugar de quatro abas separadas:

1. **Urgente** (no topo, só aparece quando há algo): itens de prioridade máxima, com a orientação de procurar atendimento. Também aparece como faixa de aviso na Visão geral.
2. **Prevenção e checkup:** o que é indicado para a idade e o sexo, ajustado pelo histórico (junta "genéricas" e "checkup").
3. **Específicas:** o que o histórico, os antecedentes e os exames pedem, por especialidade.

Cada bloco mostra a data da última atualização e um botão **"Copiar pedido para atualizar"**. O usuário cola o pedido no agente; o agente pesquisa em fontes atuais, mostra o resumo, e depois do OK grava. Cada item diz por que foi recomendado (qual dado do histórico), em que diretriz se baseia e de quando ela é. O usuário marca "feito" ou "agendado" pedindo ao agente, como já é feito hoje com as pendências.

**Viabilidade:** factível, com estas adaptações ao modelo do app:

- **Pesquisa em fontes:** quem pesquisa é o agente, não o app. Funciona se o agente do usuário tiver busca na web (o Claude Desktop, aba Code, tem). O pedido manda pesquisar, listar as fontes com data e, se não houver busca disponível, dizer isso no texto. O app não tem como garantir que a pesquisa foi feita; ele só mostra as fontes que o agente gravou.
- **Recomendações não se atualizam sozinhas.** São uma foto da data em que o agente rodou. O app pode avisar "desatualizada" quando entram exames novos depois dessa data ou depois de 12 meses, e oferecer o pedido para atualizar.
- **Urgentes não podem ser um alerta em tempo real,** porque o app não analisa nada. A urgência é decidida pelo agente no momento em que importa um exame ou faz uma análise. Hoje isso já acontece só no perfil leigo (`method/rules/profile-lay.md` manda avisar na hora quando o laudo marca um valor crítico). A proposta é valer para todos os perfis e, além de avisar na conversa, gravar o item como urgente, para o app mostrar na faixa de aviso.

**Por que três blocos e não quatro abas:** genéricas e checkup se sobrepõem; urgentes funcionam melhor como aviso que aparece sozinho do que como aba que a pessoa precisa lembrar de abrir. A decisão entre três e quatro continua com o Thiago; o esboço técnico serve para as duas.

**Esforço:** médio, porque quase tudo já existe:

- O pedido de análise já grava `people/<id>/analyses/AAAA-MM-DD_<tema>.md` (com seções Fatos registrados, Interpretação, Sugestões, Fontes e nível de evidência) e registra cada sugestão em `actions.csv` com `origin = ai`.
- `actions.csv` já tem `category` (`screening`, `exam`, `visit`, `medication`, `lifestyle`, `other`), `priority`, `due`, `status` e `source`. A Visão geral (`Overview.svelte`) já lista essas pendências.
- O frontmatter da análise já tem um campo `scope`, que o validador ainda não confere.

**Esboço técnico:**

- Cada bloco é uma análise com um `scope` conhecido (por exemplo, `prevention`, `specific`), gravada pelo pedido do bloco. Os itens vão para `actions.csv` como hoje. Assim, a aba é uma nova forma de mostrar dados que já existem, sem arquivo novo.
- Urgente: acrescentar `urgent` aos valores de `priority` em `actions.csv`. É a única mudança de formato: regra no validador (`crates/hr-core/src/validate.rs`, lista de `priority`), `format.md` e, se necessário, aumento do `schema_version` com migração simples (`crates/hr-core/src/upgrade.rs`).
- Regras do agente: seção "Recommendations" em `method/rules/core.md` com o que conta como fonte confiável (diretrizes oficiais e de sociedades médicas, com data), as especialidades a considerar (as principais mais as ligadas a `problems.csv` e aos antecedentes), a obrigação de dizer o motivo de cada item e o respeito ao perfil (no leigo, nunca sugerir mudar remédio).
- Privacidade, no texto do pedido: na pesquisa na web, enviar só o perfil (idade, sexo, doenças), nunca o histórico inteiro.
- Dois pedidos novos no catálogo (item 2): "Atualizar prevenção e checkup" e "Atualizar recomendações específicas". A urgência não tem pedido próprio: sai da importação e da análise.
- App: aba nova em `Shell.svelte` lendo análises por `scope` e `actions.csv` pelo `dashboard.rs`; faixa de aviso na Visão geral para itens `urgent` em aberto; o aviso fixo de conteúdo gerado por IA (`AI_BANNER`).
- Opcional: o validador passar a conferir os valores de `scope`.

**Sugestões em aberto (ainda não decididas):** juntar genéricas e checkup; urgentes como aviso em vez de aba; fonte e motivo em cada item; formato fixo de resposta para o app mostrar tudo igual (aqui, o formato fixo é o próprio `actions.csv` mais a análise); enviar só o perfil na pesquisa web.

## 5. Aba de laudos de exames de imagem

> Ter uma aba de laudo de exames de imagem (acho que não temos ainda)

**Versão prática:** uma aba "Imagem" com os laudos de ultrassom, raio-X, tomografia, ressonância etc., do mais recente ao mais antigo, mostrando data, exame e a conclusão. Um clique abre o laudo e o PDF original, com o laudo anterior da mesma região ao lado para comparar.

**Viabilidade:** factível e pequena. Hoje não existe essa aba (as abas são Visão geral, Exames, Medidas, Linha do tempo, Inbox, Primeiros passos, Configurações e Sobre; "Exames" mostra só laboratório). Mas os dados já existem: o agente grava os laudos em `people/<id>/exams/imaging/AAAA-MM-DD_*.md`, pelo modelo `templates/imaging.md` (Técnica, Achados principais, Conclusão, Medidas relevantes, Comparação com exame anterior), e hoje eles só aparecem na Linha do tempo com o selo "imagem".

**Esboço técnico:**

- Componente `Imaging.svelte` e aba em `Shell.svelte`, listando os eventos de tipo `imaging` que o `dashboard.rs` já carrega, com o trecho da Conclusão.
- Filtro por região ou modalidade a partir de `tags` ou do nome do arquivo (`modalidade-regiao`). Para filtros confiáveis, tornar `modality` e `region` campos do frontmatter no modelo (pede regra nova no validador e um ajuste no pedido de importação).
- Sem mudança de schema na versão simples.

---

*Mais ideias serão acrescentadas a este arquivo.*
