// Prumo aberto ou fechado, compartilhado entre o painel do assistente e o botão da barra superior.
export const prumo = $state({ aberto: false });

export function alternarPrumo() {
  prumo.aberto = !prumo.aberto;
}
