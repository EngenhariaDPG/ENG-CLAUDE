import { describe, expect, it } from 'vitest';
import { Formulario } from './formulario.svelte';

describe('kit de formulários', () => {
  it('dois envios ao mesmo tempo gravam uma vez só', async () => {
    let vezes = 0;
    let soltar: () => void = () => {};
    const form = new Formulario(() => {
      vezes++;
      return new Promise<void>((r) => (soltar = r));
    });
    const a = form.enviar();
    const b = form.enviar();
    expect(form.salvando).toBe(true);
    soltar();
    await Promise.all([a, b]);
    expect(vezes).toBe(1);
    expect(form.salvando).toBe(false);
  });

  it('erro de validação aponta o campo; outro envio limpa', async () => {
    let falhar = true;
    const form = new Formulario(async () => {
      if (falhar) throw { tipo: 'validacao', mensagem: 'E-mail inválido', campo: 'email' };
    });
    await form.enviar();
    expect(form.erro).toBe('email');
    expect(form.de('email', 'E-mail inválido')).toBe('E-mail inválido');
    expect(form.de('nome', 'Obrigatório')).toBeUndefined();
    falhar = false;
    await form.enviar();
    expect(form.erro).toBeUndefined();
  });
});
