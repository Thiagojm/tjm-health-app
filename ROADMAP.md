# Roadmap

Ideias de features para as próximas versões, com uma análise de viabilidade feita a partir do código atual. As specs das quatro fases foram aprovadas em 13/12/2026. As quatro fases estão implementadas na branch `feat/roadmap` (ainda fora da `main` e de uma release); as Fases 2, 3 e 4 foram validadas pelo usuário em 14/12/2026. O estado de execução de cada fase fica no plano dela, em `docs/plans/`.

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
| 6 | Cópia de segurança | Sim | Pequeno | Nada |
| 7 | Resumo para consulta (para imprimir) | Sim | Médio | Nada; fica melhor depois do item 4 |
| 8 | Aviso de pendências vencidas | Sim | Pequeno | Nada; divide a faixa de aviso com os urgentes do item 4 |
| 9 | Busca no prontuário | Sim | Médio | Nada |
| 10 | Modo demonstração | Sim | Pequeno a médio | Nada; o registro fictício precisa de versão em inglês no item 1 |

Os itens 6 a 10 foram sugeridos na análise e aprovados por Thiago em 13/12/2026.

**Sobreposições:**

- **2, 3 e 4 são a mesma peça:** o catálogo de pedidos. O wizard (3) é um caminho guiado pelos pedidos de entrevista e importação; as recomendações (4) são mais pedidos. Fazer o catálogo uma vez, bem feito, serve aos três.
- **Recomendações "genéricas" e "checkup" se sobrepõem:** ambas partem de idade e sexo e ajustam pelo histórico.
- **Recomendações "específicas" e a "Análise" que já existe** fazem quase a mesma coisa: olham o histórico todo e geram sugestões em `actions.csv`.
- **A troca de idioma toca todas as telas,** inclusive as novas. Se as telas novas forem feitas antes da estrutura de idiomas, os textos delas terão de ser refeitos.
- **Pendências vencidas (8) e urgentes (4)** usam a mesma faixa de aviso no topo do app.
- **Modo demonstração (10) e wizard (3)** fazem parte da mesma primeira experiência: quem ainda não tem dados pode olhar a demonstração antes de criar o registro.
- **Resumo para consulta (7)** fica mais útil quando já há recomendações (4) para incluir.

## Ordem aprovada

1. **Fase 1 — Base** (implementada): estrutura de idiomas na interface (item 1, parte A), catálogo de pedidos versionado (item 2), cópia de segurança (item 6) e área de avisos unificada com o aviso de pendências vencidas (item 8, movido da Fase 2: o lembrete de backup do item 6 aparece nessa área). Destrava o resto e protege os dados antes das features novas. [Spec](docs/specs/2026-12-13-roadmap-phase1-design.md) · [Plano](docs/plans/2026-12-13-roadmap-phase1-plan.md).
2. **Fase 2 — Primeira experiência** (implementada e validada em 14/12/2026): wizard de conta nova e dicas (item 3), modo demonstração (item 10) e aba de imagem (item 5). [Spec](docs/specs/2026-12-13-roadmap-phase2-design.md) · [Plano](docs/plans/2026-12-13-roadmap-phase2-plan.md).
3. **Fase 3 — Recomendações e consulta** (implementada e validada em 14/12/2026): recomendações (item 4), reaproveitando a área de avisos, e resumo para consulta (item 7). [Spec](docs/specs/2026-12-13-roadmap-phase3-design.md) · [Plano](docs/plans/2026-12-14-roadmap-phase3-plan.md) Implementada em 14/12/2026 (3A schema v2 e regras do agente, 3B aba Recomendações e alerta urgente, 3C resumo para consulta); validada pelo usuário em 14/12/2026, com 3A–3C testadas juntas; o botão "Imprimir" aparece também no Linux, por decisão do usuário. O merge fica para depois da Fase 4.
4. **Fase 4 — Busca e inglês completo** (implementada e validada em 14/12/2026): busca no prontuário (item 9) e tradução da interface e do registro (item 1, parte B), em três etapas (4A busca, 4B interface em inglês, 4C registro, rótulos dos analitos e demonstração em inglês). Os rótulos em inglês ficaram num arquivo só da interface (`method/reference/labels-en.csv`), sem migração de schema. [Spec](docs/specs/2026-12-13-roadmap-phase4-design.md) · [Plano](docs/plans/2026-12-14-roadmap-phase4-plan.md). Próximo passo: o merge da `feat/roadmap` na `main`, com as Fases 1–4 juntas, quando o usuário pedir.

O plano de cada fase é escrito logo antes de implementá-la. O roadmap começa depois do aceite da v1 (os testes pendentes da Fase 7 do plano base ficaram para depois e não bloqueiam).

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

**Versão prática (aprovada por Thiago em 13/12/2026):** uma aba **"Recomendações"** com três blocos, no lugar de quatro abas separadas:

1. **Urgente** (no topo, só aparece quando há algo): itens de prioridade máxima, com a orientação de procurar atendimento. Também aparece como faixa de aviso na Visão geral.
2. **Prevenção e checkup:** o que é indicado para a idade e o sexo, ajustado pelo histórico (junta "genéricas" e "checkup").
3. **Específicas:** o que o histórico, os antecedentes e os exames pedem, por especialidade.

Cada bloco mostra a data da última atualização e um botão **"Copiar pedido para atualizar"**. O usuário cola o pedido no agente; o agente pesquisa em fontes atuais, mostra o resumo, e depois do OK grava. Cada item diz por que foi recomendado (qual dado do histórico), em que diretriz se baseia e de quando ela é. O usuário marca "feito" ou "agendado" pedindo ao agente, como já é feito hoje com as pendências.

**Viabilidade:** factível, com estas adaptações ao modelo do app:

- **Pesquisa em fontes:** quem pesquisa é o agente, não o app. Funciona se o agente do usuário tiver busca na web (o Claude Desktop, aba Code, tem). O pedido manda pesquisar, listar as fontes com data e, se não houver busca disponível, dizer isso no texto. O app não tem como garantir que a pesquisa foi feita; ele só mostra as fontes que o agente gravou.
- **Recomendações não se atualizam sozinhas.** São uma foto da data em que o agente rodou. O app pode avisar "desatualizada" quando entram exames novos depois dessa data ou depois de 12 meses, e oferecer o pedido para atualizar.
- **Urgentes não podem ser um alerta em tempo real,** porque o app não analisa nada. A urgência é decidida pelo agente no momento em que importa um exame ou faz uma análise. Hoje isso já acontece só no perfil leigo (`method/rules/profile-lay.md` manda avisar na hora quando o laudo marca um valor crítico). A proposta é valer para todos os perfis e, além de avisar na conversa, gravar o item como urgente, para o app mostrar na faixa de aviso.

**Por que três blocos e não quatro abas:** genéricas e checkup se sobrepõem; urgentes funcionam melhor como aviso que aparece sozinho do que como aba que a pessoa precisa lembrar de abrir.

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

**Decidido (13/12/2026):** genéricas e checkup juntas em "Prevenção e checkup"; urgentes como bloco e aviso, não como aba própria; fonte e motivo em cada item; formato fixo de resposta (o próprio `actions.csv` mais a análise); só o perfil vai na pesquisa web.

## 5. Aba de laudos de exames de imagem

> Ter uma aba de laudo de exames de imagem (acho que não temos ainda)

**Versão prática:** uma aba "Imagem" com os laudos de ultrassom, raio-X, tomografia, ressonância etc., do mais recente ao mais antigo, mostrando data, exame e a conclusão. Um clique abre o laudo e o PDF original, com o laudo anterior da mesma região ao lado para comparar.

**Viabilidade:** factível e pequena. Hoje não existe essa aba (as abas são Visão geral, Exames, Medidas, Linha do tempo, Inbox, Primeiros passos, Configurações e Sobre; "Exames" mostra só laboratório). Mas os dados já existem: o agente grava os laudos em `people/<id>/exams/imaging/AAAA-MM-DD_*.md`, pelo modelo `templates/imaging.md` (Técnica, Achados principais, Conclusão, Medidas relevantes, Comparação com exame anterior), e hoje eles só aparecem na Linha do tempo com o selo "imagem".

**Esboço técnico:**

- Componente `Imaging.svelte` e aba em `Shell.svelte`, listando os eventos de tipo `imaging` que o `dashboard.rs` já carrega, com o trecho da Conclusão.
- Filtro por região ou modalidade a partir de `tags` ou do nome do arquivo (`modalidade-regiao`). Para filtros confiáveis, tornar `modality` e `region` campos do frontmatter no modelo (pede regra nova no validador e um ajuste no pedido de importação).
- Sem mudança de schema na versão simples.

## 6. Cópia de segurança

**Versão prática:** um botão "Fazer cópia de segurança" em Configurações, que salva a pasta inteira do registro (com os PDFs originais) num arquivo `.zip` no local que o usuário escolher, por exemplo um pendrive ou HD externo. O app mostra a data da última cópia e lembra quando passar de 30 dias.

**Por que:** os dados ficam só neste computador, em texto puro, e hoje o app não faz backup (está nos avisos iniciais, `NOTICES` em `app/src/lib/text.ts`). Perder o computador é perder o prontuário.

**Viabilidade:** factível e pequena. O app escreve só fora da pasta do registro, então não muda a regra de que ele não mexe em `people/` (spec §4.8).

**Esboço técnico:**

- Comando Tauri novo em `app/src-tauri/src/commands.rs` que compacta a pasta do registro no destino escolhido pelo diálogo de pasta (`@tauri-apps/plugin-dialog`, já usado). Precisa de uma biblioteca de zip no Rust (dependência nova).
- Data da última cópia por registro guardada em `AppState` (`appstate.rs`), e lembrete na faixa de aviso (item 8) quando passar de 30 dias.
- Avisar que a cópia não é criptografada, como a própria pasta, e sugerir guardá-la num disco criptografado. Atualizar o texto dos avisos iniciais.
- Opcional, depois: restaurar a partir de uma cópia (abrir o `.zip` numa pasta nova e abrir o registro).

## 7. Resumo para consulta

**Versão prática:** um botão "Resumo para consulta" que monta uma página para imprimir ou salvar em PDF, com remédios em uso, alergias, problemas ativos, exames alterados recentes, últimas medidas e pendências. O usuário leva ao médico ou mostra no celular.

**Por que:** é o uso mais comum do prontuário numa consulta, e hoje essas informações estão espalhadas em várias abas.

**Viabilidade:** factível, sem IA e sem escrever no registro: o app só junta o que já carrega.

**Esboço técnico:**

- Componente `ConsultSummary.svelte` com os dados que o `dashboard.rs` já entrega (problemas, pendências, exames com `flag`, medidas). Remédios e alergias estão em Markdown (`04-medications.md`, `05-allergies-vaccines.md`), então entram como o texto desses arquivos, renderizado.
- Impressão pelo próprio WebView (`window.print()`) com CSS de impressão, que também permite "salvar como PDF".
- Data de geração e o aviso de que não substitui avaliação médica no rodapé.
- Depois do item 4, incluir os itens urgentes e as recomendações em aberto.

## 8. Aviso de pendências vencidas

**Versão prática:** ao abrir o app, uma faixa no topo mostra quantas pendências passaram do prazo (por exemplo, "2 pendências vencidas"), com um clique que leva até elas. A mesma faixa mostra os itens urgentes do item 4 e o lembrete de cópia de segurança do item 6.

**Por que:** hoje as pendências vencidas só aparecem ordenadas na Visão geral (`Overview.svelte`); quem abre outra aba não vê.

**Viabilidade:** factível e pequena. O app só lê `actions.csv` (`due` e `status`), que já carrega.

**Esboço técnico:**

- Componente `Alerts.svelte` no topo de `Shell.svelte`, alimentado pelos dados do `dashboard.rs` (pendências em aberto com `due` anterior a hoje).
- Opcional: notificação do sistema operacional ao abrir o app, com o plugin de notificação do Tauri (dependência e permissão novas em `capabilities/default.json`). Sem rede, sem lembretes com o app fechado.

## 9. Busca no prontuário

**Versão prática:** uma caixa de busca no topo do app que procura um termo (por exemplo, "tireoide" ou "ferritina") em consultas, laudos, análises e tabelas de exames ao mesmo tempo, e mostra os trechos encontrados com a data. Um clique abre o documento.

**Por que:** com o tempo o prontuário cresce, e achar quando algo apareceu pela primeira vez fica difícil navegando aba por aba.

**Viabilidade:** factível. Os arquivos são texto (Markdown e CSV) e o volume é pequeno. Não busca dentro dos PDFs originais, só no que o agente transcreveu.

**Esboço técnico:**

- Comando Tauri que percorre `people/<id>/` (Markdown e CSV), sem ler `attachments/`, e devolve arquivo, linha e trecho. Respeitar o confinamento de caminhos que já existe (`app/src-tauri/src/confine.rs`).
- Busca sem diferenciar acentos e maiúsculas; nos exames, procurar também pelos sinônimos de `reference/analytes.csv`.
- Resultado abre no `DocumentView` que já existe.

## 10. Modo demonstração

**Versão prática:** na tela inicial, um botão "Ver demonstração" que abre um registro com uma pessoa fictícia, com exames, gráficos, linha do tempo e análise, para conhecer o app antes de ter dados próprios. Uma faixa avisa que os dados são fictícios.

**Por que:** um registro novo começa vazio, e fica difícil entender para que serve o app antes de passar pela entrevista e pela importação.

**Viabilidade:** factível. Já existe um registro fictício completo nos testes (`crates/hr-core/tests/fixtures/v1/`, pessoa "ana").

**Esboço técnico:**

- Embutir uma cópia desse registro fictício no app e, ao clicar, copiá-la para uma pasta temporária e abri-la em modo só leitura (`read_only`, que o `Shell` já respeita).
- Faixa fixa "Demonstração com dados fictícios" e botão "Criar meu registro", que leva ao wizard (item 3).
- Registro fictício em inglês quando o item 1 (parte B) for feito.

---

*Mais ideias serão acrescentadas a este arquivo.*
