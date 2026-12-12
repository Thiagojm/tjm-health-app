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
};

export const SYNC_WARNING =
  "Esta pasta parece estar numa pasta sincronizada (OneDrive, Dropbox, Google Drive ou iCloud): seus dados sairão deste computador.";
