-- Eng ERP 1.3 — o mapa dos clientes (pedido do Denys, ADR 0048): onde fica cada endereço. É um
-- guardado das buscas no Nominatim (OpenStreetMap), pela chave do endereço normalizado (rua, bairro,
-- cidade, UF, CEP): mudou o endereço, muda a chave e ele é procurado de novo. `achado` falso = não
-- achou (o mapa usa o centro da cidade e não pergunta de novo). Não é dado do usuário: não entra na
-- auditoria (refazer é só procurar de novo).
CREATE TABLE cadastro.local (
    chave VARCHAR(700) PRIMARY KEY,
    achado BOOLEAN NOT NULL,
    lat DOUBLE PRECISION,
    lon DOUBLE PRECISION,
    localizado_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3),
    CONSTRAINT ck_local_achado CHECK (achado = (lat IS NOT NULL AND lon IS NOT NULL))
);
