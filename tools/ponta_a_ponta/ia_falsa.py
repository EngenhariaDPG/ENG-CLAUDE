# IA falsa compatível com a API da OpenAI (só para o ponta a ponta): responde pelo texto do sistema
import json, re
from http.server import BaseHTTPRequestHandler, HTTPServer
class H(BaseHTTPRequestHandler):
    def do_POST(self):
        p = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
        sis, usu = p['messages'][0]['content'], p['messages'][1]['content']
        if 'monta orçamentos' in sis:
            ids = [l for l in usu.splitlines() if l.startswith('- ') and 'PMOC' in l.upper()]
            sid = ids[0][2:].split(':')[0] if ids else '0'
            r = {'itens': [{'servico': sid, 'quantidade': 12, 'motivo': 'PMOC dos 12 aparelhos'}]}
        elif 'redige textos' in sis:
            r = {'texto': 'Texto redigido pela IA (ponta a ponta) a partir dos fatos.'}
        elif 'nota fiscal' in sis:
            r = {'emitente': 'Manutenções Exemplo Ltda', 'descricao': 'Manutenção do compressor', 'vencimento': None}
        elif 'Você é o Prumo' in sis:
            r = {'acao': 'resumo_os', 'mensagem': 'Vou olhar as OS.'} if 'Vou olhar' not in usu else {'acao': 'responder', 'mensagem': 'Não há OS atrasadas.'}
        else:
            r = {}
        b = json.dumps({'choices': [{'message': {'content': json.dumps(r)}}]}).encode()
        self.send_response(200); self.send_header('content-type', 'application/json'); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
    def log_message(self, *a): pass
HTTPServer(('127.0.0.1', 8797), H).serve_forever()
