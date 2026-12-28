"""Loopback-only HTTPS WebDAV and OPDS fixture. Disposable login supplied on stdin."""
from base64 import b64encode
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import os
import io
import zipfile
from urllib.parse import parse_qs, unquote, urlsplit
import json
from pathlib import Path
import shutil
import ssl
import subprocess
import sys
import tempfile
import threading

jacket = (Path(__file__).resolve().parents[1] / "src-tauri/icons/32x32.png").read_bytes()
archive = io.BytesIO()
with zipfile.ZipFile(archive, "w") as z:
    z.writestr("mimetype", "application/epub+zip")
    z.writestr("META-INF/container.xml", '<container><rootfile full-path="Book/main.opf"/></container>')
    z.writestr("Book/main.opf", '<package><metadata><title>Fixture</title></metadata><manifest>'
               '<item properties="cover-image" href="../Images/Book%20Cover.png"/></manifest></package>')
    z.writestr("Images/Book Cover.png", jacket)
    z.writestr("Book/chapter.txt", b"unrequested chapter " * 20000)
publication = archive.getvalue()


class DAV(BaseHTTPRequestHandler):
    items = {}
    folders = set()
    lock = threading.Lock()
    attempts = 0

    def log_message(self, *_):
        pass

    def send(self, code, data=b""):
        self.send_response(code)
        self.send_header("Content-Length", str(len(data)))
        if data:
            self.send_header("ETag", self.etag(data))
        self.end_headers()
        if data:
            self.wfile.write(data)

    @staticmethod
    def etag(data):
        return '"' + sha256(data).hexdigest() + '"'

    def authorized(self):
        if self.headers.get("Authorization") != auth:
            self.send(401)
            return False
        return True

    def do_MKCOL(self):
        if not self.authorized():
            return
        if self.headers.get("Content-Length", "0") != "0":
            return self.send(415)
        if self.path.endswith("/Forbidden/"):
            return self.send(403)
        if self.path.endswith("/Missing/Child/"):
            return self.send(409)
        if not self.path.endswith("50%25/") or not unquote(self.path).endswith("/.App/Bücher + 50%/"):
            return self.send(400)
        with self.lock:
            if self.path in self.folders:
                return self.send(405)
            self.folders.add(self.path)
        self.send(201)

    def do_PROPFIND(self):
        if self.authorized():
            if self.headers.get("Depth") == "1":
                n = int(self.headers.get("Content-Length", "0"))
                self.rfile.read(n)
                if self.path != "/dav/" and not self.path.startswith("/remote.php/dav/files/"):
                    return self.send(404)
                def row(suffix, kind, size=None):
                    length = "" if size is None else f"<d:getcontentlength>{size}</d:getcontentlength>"
                    return (f'<d:response><d:href>{self.path}{suffix}</d:href><d:propstat>'
                            f'<d:prop>{length}<d:resourcetype>{kind}</d:resourcetype><d:getetag>"one"</d:getetag>'
                            '</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>')
                body = ('<d:multistatus xmlns:d="DAV:">' + row("", "<d:collection/>") +
                        row("B%C3%BCcher%20%231/", "<d:collection/>") +
                        row("Jetty.txt", "") + row("Shore.epub", "", len(publication)) + '</d:multistatus>')
                return self.send(207, body.encode())
            self.send(207 if self.headers.get("Depth") == "0" else 400)

    def do_GET(self):
        if self.path.startswith("/releases"):
            if self.headers.get("Authorization") != "Bearer " + sha256(auth.encode()).hexdigest():
                return self.send(404)
            content = b"synthetic release package"
            if self.path == "/releases?per_page=100":
                asset = dict(id=19, name="Strigis-Reader-99.0.0-windows-x64-portable.zip",
                             size=len(content), digest="sha256:" + sha256(content).hexdigest(),
                             state="uploaded")
                return self.send(200, json.dumps([dict(tag_name="v99.0.0", draft=False,
                                                        prerelease=False, assets=[asset])]).encode())
            if self.path == "/releases/assets/19" and self.headers.get("Accept") == "application/octet-stream":
                return self.send(200, content)
            return self.send(400)
        if not self.authorized():
            return
        if self.path.startswith("/index.php/core/preview.png?"):
            if parse_qs(urlsplit(self.path).query).get("file") != ["/Shore.epub"]:
                return self.send(404)
            self.send_response(200)
            self.send_header("Content-Type", "image/png")
            self.send_header("Content-Length", str(len(jacket)))
            self.end_headers()
            self.wfile.write(jacket)
            return
        if self.path.endswith("/Shore.epub"):
            requested = self.headers.get("Range", "")
            if not requested.startswith("bytes="):
                return self.send(400)
            first, last = map(int, requested[6:].split("-"))
            if not 0 <= first <= last < len(publication) or last - first > 65536:
                return self.send(416)
            self.send_response(206)
            self.send_header("Content-Range", f"bytes {first}-{last}/{len(publication)}")
            self.send_header("Content-Length", str(last - first + 1))
            self.send_header("ETag", '"one"')
            self.end_headers()
            self.wfile.write(publication[first:last + 1])
            return
        if self.path.endswith("/Jetty.txt"):
            return self.send(200, b"The last boat left the jetty.")
        if self.path == "/opds":
            return self.send(200, b'{"metadata":{"title":"Shelf"},"publications":['
                b'{"metadata":{"title":"Shore"},"links":[{"href":"/book.txt",'
                b'"rel":"http://opds-spec.org/acquisition","type":"text/plain"}]}]}')
        if self.path == "/book.txt":
            return self.send(200, b"The wind rose and the quiet shore disappeared.")
        if self.path == "/redirect":
            self.send_response(302)
            self.send_header("Location", "/book.txt")
            return self.end_headers()
        with self.lock:
            data = self.items.get(self.path)
            self.send(200, data) if data else self.send(404)

    def do_PUT(self):
        if not self.authorized():
            return
        with self.lock:
            old = self.items.get(self.path)
            if old and self.headers.get("If-Match") != self.etag(old):
                return self.send(412)
            if not old and self.headers.get("If-None-Match") != "*":
                return self.send(412)
            size = int(self.headers.get("Content-Length", "-1"))
            if not 0 < size <= 16 * 1024 * 1024:
                return self.send(400)
            data = self.rfile.read(size)
            if len(data) != size:
                return self.send(400)
            DAV.attempts += 1
            if DAV.attempts == 1:
                return self.send(503)
            self.items[self.path] = data
            if DAV.attempts == 2:
                # The first commit succeeds but the connection closes before the response.
                self.close_connection = True
                return
            self.send(204 if old else 201)

def serve():
    exe = shutil.which("openssl") or str(Path(os.environ.get("ProgramFiles", "")) / "Git/usr/bin/openssl.exe")
    with tempfile.TemporaryDirectory() as folder:
        cert, key = Path(folder) / "cert.pem", Path(folder) / "key.pem"
        subprocess.run([exe, "req", "-x509", "-nodes", "-newkey", "rsa:2048", "-days", "1",
                        "-subj", "/CN=localhost", "-addext", "subjectAltName=IP:127.0.0.1",
                        "-addext", "basicConstraints=critical,CA:FALSE", "-keyout", key, "-out", cert],
                       check=True, stderr=subprocess.DEVNULL)
        tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        tls.load_cert_chain(cert, key)
        server = ThreadingHTTPServer(("127.0.0.1", 0), DAV)
        server.socket = tls.wrap_socket(server.socket, server_side=True)
        print(server.server_port, b64encode(cert.read_bytes()).decode(), flush=True)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        sys.stdin.read()
        server.shutdown()
        server.server_close()

if __name__ == "__main__":
    auth = "Basic " + b64encode(sys.stdin.buffer.readline().strip()).decode()
    serve()
