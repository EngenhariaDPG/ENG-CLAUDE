// Kit de formulários (etapa 6 da ADR 0022): o estado de um formulário que salva no servidor.
//
//   const form = new Formulario(async () => {
//     const r = await chamar('contato_salvar', { … });
//     toast.ok('Contato salvo');
//     aberto = false;
//   });
//
// `form.enviar()` não roda duas vezes ao mesmo tempo (dois cliques não gravam dois registros), mostra
// o erro do servidor num aviso e guarda em `form.erro` o campo que ele apontou (validação).

import { tratarErro } from '../canal';

export class Formulario {
  /** está gravando agora (o botão de salvar fica desligado) */
  salvando = $state(false);
  /** campo que o servidor recusou, quando o erro é de validação */
  erro = $state<string | undefined>();

  /**
   * `acao` grava; `tratar` mostra o erro e devolve o campo recusado (padrão: o aviso do programa —
   * as telas de um complemento passam o tratamento que o ERP entrega a elas).
   */
  constructor(
    private readonly acao: () => unknown,
    private readonly tratar: (e: unknown) => string | undefined = tratarErro,
  ) {}

  /** Salva: um envio de cada vez; erro vira aviso e `erro` aponta o campo. */
  enviar = async (): Promise<void> => {
    if (this.salvando) return;
    this.salvando = true;
    this.erro = undefined;
    try {
      await this.acao();
    } catch (e) {
      this.erro = this.tratar(e);
    } finally {
      this.salvando = false;
    }
  };

  /** Esquece o erro (ao abrir o formulário de novo). */
  limpar(): void {
    this.erro = undefined;
  }

  /** A mensagem do campo, se foi ele que o servidor recusou. */
  de(campo: string, mensagem: string): string | undefined {
    return this.erro === campo ? mensagem : undefined;
  }
}

/**
 * Recusa o envio pela tela, do mesmo jeito que o servidor recusaria: dentro da ação do
 * `Formulario`, mostra o aviso e marca o campo (`form.erro`).
 */
export function recusar(campo: string, mensagem: string): never {
  throw { tipo: 'validacao', mensagem, campo };
}
