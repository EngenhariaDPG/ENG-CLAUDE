-- 2.41 — o mapa dos clientes (pedido do Denys, ADR 0048): onde fica cada endereço, guardado das
-- buscas no Nominatim (OpenStreetMap) pela chave do endereço normalizado (rua, bairro, cidade, UF,
-- CEP). Serve às empresas e aos contatos das campanhas. `achado` falso = não achou (o mapa usa o
-- centro da cidade e não pergunta de novo). Não é dado do usuário: não entra na auditoria.
CREATE TABLE crm.local_endereco (
    chave VARCHAR(700) NOT NULL,
    achado BOOLEAN NOT NULL,
    lat DOUBLE PRECISION,
    lon DOUBLE PRECISION,
    localizado_em TIMESTAMP(3) NOT NULL DEFAULT LOCALTIMESTAMP(3),
    PRIMARY KEY (chave),
    CONSTRAINT ck_local_endereco_achado CHECK (achado = (lat IS NOT NULL AND lon IS NOT NULL))
);
