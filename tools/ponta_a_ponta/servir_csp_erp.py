# Repassa o ERP de teste (porta 8799) na porta 8796 com a CSP do programa de verdade (fase 22): a mesma do
# `erp/apps/desktop/tauri.conf.json`, com o nonce que o Tauri põe no style-src (ele anula o 'unsafe-inline').
# Assim o fase22.py confere que as imagens de satélite passam pela CSP do instalador.
import http.server, json, os, sys, urllib.request

RAIZ = os.path.join(os.path.dirname(__file__), '..', '..')
conf = json.load(open(os.path.join(RAIZ, 'erp/apps/desktop/tauri.conf.json')))
CSP = conf['app']['security']['csp'].replace("style-src 'self' 'unsafe-inline'", "style-src 'self' 'unsafe-inline' 'nonce-abc123'")
# o programa de verdade fala com o servidor pelo `ipc:`; aqui é o próprio endereço (o 'self')
CSP = CSP.replace("default-src 'self'", "default-src 'self'; connect-src 'self'")
ERP = 'http://127.0.0.1:8799'


class Repasse(http.server.BaseHTTPRequestHandler):
    def _repassar(self, corpo=None):
        req = urllib.request.Request(ERP + self.path, data=corpo, method=self.command,
                                     headers={k: v for k, v in self.headers.items() if k.lower() not in ('host', 'content-length')})
        try:
            r = urllib.request.urlopen(req, timeout=180)
            status, cab, dados = r.status, r.headers, r.read()
        except urllib.error.HTTPError as e:
            status, cab, dados = e.code, e.headers, e.read()
        self.send_response(status)
        for k, v in cab.items():
            if k.lower() not in ('content-length', 'transfer-encoding', 'connection', 'content-security-policy'):
                self.send_header(k, v)
        if 'text/html' in (cab.get('content-type') or ''):
            self.send_header('Content-Security-Policy', CSP)
        self.send_header('Content-Length', str(len(dados)))
        self.end_headers()
        self.wfile.write(dados)

    def do_GET(self):
        self._repassar()

    def do_POST(self):
        self._repassar(self.rfile.read(int(self.headers.get('content-length') or 0)))

    def log_message(self, *a):
        pass


if __name__ == '__main__':
    print(CSP, file=sys.stderr)
    http.server.ThreadingHTTPServer(('127.0.0.1', 8796), Repasse).serve_forever()
