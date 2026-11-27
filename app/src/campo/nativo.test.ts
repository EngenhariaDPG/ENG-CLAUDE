// O texto dos erros do Eng Campo (fase 8, F8-R07: o pareamento pelo QR). Os plugins do Tauri
// rejeitam com texto ou objeto; a 1.0.1 mostrava "[object Object]" no aviso.
import { describe, expect, it } from 'vitest';
import { textoDoErro } from './nativo';

describe('[F8-R07] o texto do erro no aviso do Eng Campo', () => {
  it('Error, texto puro e objeto com mensagem', () => {
    expect(textoDoErro(new Error('falhou'))).toBe('falhou');
    expect(textoDoErro('cancelled')).toBe('cancelled');
    expect(textoDoErro({ message: 'sem rede' })).toBe('sem rede');
  });
  it('objeto sem mensagem vira JSON, nunca "[object Object]"', () => {
    expect(textoDoErro({ codigo: 3 })).toBe('{"codigo":3}');
    expect(textoDoErro(undefined)).toBe('undefined');
    expect(textoDoErro('')).toBe('Erro sem descrição');
  });
  it('a falta de permissão da câmera em português', () => {
    expect(textoDoErro('No permission to use camera. Did you request it yet?')).toMatch(/permissão para usar a câmera/);
  });
});
