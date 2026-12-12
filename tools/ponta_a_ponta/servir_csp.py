# Serve uma pasta com a CSP parecida com a do Tauri (com nonce no style-src, que anula o 'unsafe-inline'): fase19.py.
import http.server, functools, sys
class H(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header('Content-Security-Policy', "default-src 'self'; script-src 'self' blob:; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline' 'nonce-abc123'; connect-src 'self' http: https:")
        super().end_headers()
    def log_message(self, *a): pass
http.server.ThreadingHTTPServer(('127.0.0.1', 8795), functools.partial(H, directory=sys.argv[1])).serve_forever()
