# ADR 0008 — Validação dos contatos da Receita (Eng 1.5)

**Contexto.** O telefone e o e-mail da base da Receita são os que a empresa informou na abertura. Muitas vezes estão
desatualizados ou são do contador que fez o registro. Ligar ou mandar e-mail para o contador queima a abordagem e a
reputação do Gmail. O engenheiro pediu uma etapa que confira o contato da Receita com o Google Maps e com os sites da
empresa.

**Decisões.**
- **Fontes independentes contam; cópias da Receita não.** Contatos extraídos do que a pesquisa já guardou
  (`lead_fonte`):
  - site e redes sociais;
  - cada resultado da busca separado, classificado pelo domínio. Os sites de consulta de CNPJ (`pesquisa::DIRETORIOS`)
    aparecem como fonte, mas não confirmam nada.
  - Comparação de telefone pela chave DDD + 8 últimos dígitos, para que o 9 do celular não atrapalhe.
- **Contador pela própria base.** Conta quantas outras empresas (CNPJ básico diferente) têm o mesmo telefone,
  com e sem o 9, ou o mesmo e-mail. A migration 0009 cria os índices para isso. Acima do limite (padrão 5), ou com
  "contab" no e-mail, o contato vira "provável contador".
- **Google Maps opcional pela Places API (New), Text Search,** com a chave da conta do escritório.
  - FieldMask só com id, nome, endereço, telefone, site e situação.
  - Limite mensal no Eng (900, abaixo da cota grátis de 1.000 da faixa Enterprise), contado em `parametro` antes de
    cada chamada.
  - A consulta é reaproveitada por 30 dias. Em lote, o Maps só é consultado para quem vai ser abordado (nota mínima
    ou já com mensagens/aprovado).
  - Pelos termos do Google, o supervisor apaga os dados do Maps depois de 30 dias e guarda só o `place_id`.
  - Lugar escolhido por nome + cidade, ou pelo mesmo telefone da Receita.
  - `CLOSED_PERMANENTLY` marca a empresa como fechada.
- **DNS por HTTPS para o domínio do e-mail** (`dns.google/resolve`, configurável). Não precisa de crate de DNS nem da
  configuração de rede do Windows. Se a consulta falhar, o contato não é marcado como inválido (sem certeza, sem veredito).
- **A escolha fica gravada no lead** (`contatos_validos`). Assim `email_do_lead`/`whatsapp_do_lead` continuam
  síncronos: com validação usam a escolha; sem validação, a regra antiga.
- **O engenheiro vence.** `confirmado_engenheiro`/`errado_engenheiro` sobrevivem a novas validações. Contatos que ele
  acrescenta ficam mesmo sem aparecer em fonte nenhuma. Os ids dos contatos não mudam ao revalidar (upsert).

**Consequências.**
- Migration 0009. Os índices novos deixam a importação da Receita um pouco mais lenta, e a primeira abertura com
  estados grandes já importados demora alguns minutos.
- Teste de integração com Maps e DNS falsos. E2E com o mesmo mock em Python.
