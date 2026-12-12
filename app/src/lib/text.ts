// User-facing pt-BR texts shared by several screens.

/** Spec §4.9 notices, accepted before the first folder and kept under "Sobre". */
export const NOTICES: string[] = [
  "O app organiza os seus registros de saúde. Ele não faz diagnóstico e não substitui avaliação médica. Análises feitas por IA podem conter erros.",
  "Tudo fica nesta pasta, neste computador. O app não tem telemetria.",
  "Os documentos que o seu agente de IA lê são enviados ao provedor de IA que você escolheu, sob os termos desse provedor.",
  "O app verifica atualizações no GitHub (ligado por padrão; pode ser desligado nas configurações). Nenhum dado de saúde é enviado.",
  "O app não criptografa nem faz backup dos seus dados. Use criptografia de disco (BitLocker/LUKS) e mantenha cópias de segurança.",
];

export const DISCLAIMER = "Este app não substitui avaliação médica.";

export const PROFILE_LABEL: Record<string, string> = {
  lay: "Leigo (linguagem simples)",
  "health-professional": "Profissional de saúde",
};

export const ACTION_LABEL: Record<string, string> = {
  unchanged: "igual",
  create: "criar",
  replace: "atualizar",
  "keep-user": "mantido (editado por você)",
  merge: "mesclar",
  conflict: "conflito",
  restore: "apagado por você",
  "append-rows": "acrescentar linhas",
  "merge-rows": "mesclar linhas",
  deleted: "apagado (mantido)",
};

export const SYNC_WARNING =
  "Esta pasta parece estar numa pasta sincronizada (OneDrive, Dropbox, Google Drive ou iCloud): seus dados sairão deste computador.";

export const ORIGIN_LABEL: Record<string, string> = { ai: "IA", user: "usuário", clinician: "médico" };
export const PRIORITY_LABEL: Record<string, string> = { high: "alta", medium: "média", low: "baixa" };
export const CATEGORY_LABEL: Record<string, string> = {
  screening: "rastreamento",
  exam: "exame",
  visit: "consulta",
  medication: "medicação",
  lifestyle: "estilo de vida",
  other: "outro",
};
export const STATUS_LABEL: Record<string, string> = { active: "ativo", monitoring: "em acompanhamento" };
export const KIND_LABEL: Record<string, string> = {
  lab: "exame laboratorial",
  imaging: "imagem",
  visit: "consulta",
  analysis: "análise (IA)",
  procedure: "procedimento",
  other: "outro",
};
export const PANEL_LABEL: Record<string, string> = {
  cbc: "Hemograma",
  lipids: "Lipídios",
  metabolic: "Metabólico",
  renal: "Função renal",
  liver: "Função hepática",
  thyroid: "Tireoide",
  inflammation: "Inflamação",
  serology: "Sorologias",
  vitamins: "Vitaminas",
  hormones: "Hormônios",
  urine: "Urina",
  outros: "Outros",
};
export const FLAG_LABEL: Record<string, string> = { H: "alto", L: "baixo", A: "alterado" };
export const AI_BANNER =
  "Análise gerada por IA: pode conter erros e não substitui avaliação médica. Confira os fatos nas fontes citadas.";

/** `YYYY-MM-DD` → `DD/MM/YYYY` (partial dates keep their parts). */
export function brDate(d: string): string {
  const p = d.split("-");
  return p.reverse().join("/");
}
