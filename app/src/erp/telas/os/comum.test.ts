// A conta da redução das fotos (o resto da tela fala com o servidor).
import { describe, expect, it } from 'vitest';
import { medidas } from './comum';

describe('fotos da OS', () => {
  it('cabe em 1600 px sem distorcer e não aumenta foto pequena', () => {
    expect(medidas(4000, 3000)).toEqual([1600, 1200]);
    expect(medidas(3000, 4000)).toEqual([1200, 1600]);
    expect(medidas(800, 600)).toEqual([800, 600]);
  });
});
