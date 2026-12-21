"""Build original reading samples. No downloads or third-party text."""
from pathlib import Path
import struct
import zlib
import zipfile

out = Path(".tools/reader-books")
out.mkdir(parents=True, exist_ok=True)

def png(color):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))
    rows = (b"\0" + bytes(color)*300)*440
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR",struct.pack(">IIBBBBB",300,440,8,2,0,0,0))
            + chunk(b"IDAT",zlib.compress(rows)) + chunk(b"IEND",b""))

def pdf():
    objects = ["<< /Type /Catalog /Pages 2 0 R >>",
               "<< /Type /Pages /Count 3 /Kids [4 0 R 6 0 R 8 0 R] >>",
               "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    for i, word in enumerate(["Pearl","Jasper","Quartz"]):
        stream = f"BT /F1 32 Tf 50 390 Td ({word} {i+1}) Tj ET\n"
        objects += [f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 360 500] /Resources << /Font << /F1 3 0 R >> >> /Contents {5+2*i} 0 R >>",
                    f"<< /Length {len(stream)} >>\nstream\n{stream}endstream"]
    data = "%PDF-1.6\n"
    offsets = []
    for i, obj in enumerate(objects,1):
        offsets.append(len(data))
        data += f"{i} 0 obj\n{obj}\nendobj\n"
    start = len(data)
    data += f"xref\n0 {len(objects)+1}\n0000000000 65535 f \n"
    data += "".join(f"{n:010} 00000 n \n" for n in offsets)
    data += f"trailer\n<< /Size {len(objects)+1} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n"
    return data.encode()

def prose(n):
    return f"Marker {n}. Above the still water a heron climbed into the blue. The island grew smaller as we sailed east."

def epub(version):
    with zipfile.ZipFile(out/f"Island{version}.epub","w") as z:
        def add(name, value):
            z.writestr(zipfile.ZipInfo(name),value)
        add("mimetype","application/epub+zip")
        add("META-INF/container.xml",'<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>')
        nav = '<item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/>' if version==3 else ""
        add("OPS/package.opf",f"""<package xmlns="http://www.idpf.org/2007/opf" version="{version}.0" unique-identifier="uid">
        <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="uid">urn:uuid:7134deac-5665-47cc-a796-e3e8b3cf713{version}</dc:identifier><dc:title>Island {version}</dc:title><dc:language>en</dc:language><dc:creator>Strigis</dc:creator><meta name="cover" content="img"/></metadata>
        <manifest>{nav}<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
        <item id="a" href="a.xhtml" media-type="application/xhtml+xml"/><item id="b" href="b.xhtml" media-type="application/xhtml+xml"/><item id="img" href="blue.png" media-type="image/png"/></manifest>
        <spine toc="ncx"><itemref idref="a"/><itemref idref="b"/></spine></package>""")
        titles = [("a","Departure"),("b","Landfall")]
        points = "".join(f'<navPoint id="pt{i}" playOrder="{i}"><navLabel><text>{title}</text></navLabel><content src="{letter}.xhtml"/></navPoint>' for i,(letter,title) in enumerate(titles,1))
        add("OPS/toc.ncx",f'<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1"><head/><docTitle><text>Island</text></docTitle><navMap>{points}</navMap></ncx>')
        links = "".join(f'<li><a href="{letter}.xhtml">{title}</a></li>' for letter,title in titles)
        if version==3:
            add("OPS/nav.xhtml",f'<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body><nav epub:type="toc"><ol>{links}</ol></nav></body></html>')
        add("OPS/blue.png",png((43,97,132)))
        for j,(letter,title) in enumerate(titles):
            body="".join(f"<p>{prose(i)}</p>" for i in range(100*j,100*j+80))
            add(f"OPS/{letter}.xhtml", f'<html xmlns="http://www.w3.org/1999/xhtml"><head><title>{title}</title></head><body><h1>{title}</h1>{body}<img src="blue.png" alt="Sea"/></body></html>')

epub(2)
epub(3)
(out/"Stones.pdf").write_bytes(pdf())
(out/"River.txt").write_text("\n\n".join(prose(i) for i in range(200)),encoding="utf-8")
(out/"Sand.fb2").write_text('<FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0"><description><title-info><book-title>Sand</book-title></title-info></description><body><section><title><p>Dunes</p></title><p>A speck of gold.</p></section><section><title><p>Tide</p></title><p>The moon rose.</p></section></body></FictionBook>', encoding="utf-8")
with zipfile.ZipFile(out/"Prism.cbz","w") as archive:
    for name,color in [("10",(193,50,45)),("2",(30,148,91)),("1",(40,88,189))]:
        archive.writestr(zipfile.ZipInfo(f"pages/{name}.png"),png(color))

# A standalone unencrypted, uncompressed PalmDOC/MOBI 6 with one text record.
title = b"North"
text = b"<html><head><title>North</title></head><body><h1>North</h1><p>Marker 7. A bird circled.</p><mbp:pagebreak/><p>Marker 8. The wind rose.</p></body></html>"
header = bytearray(78)
header[:len(title)] = title
header[60:68] = b"BOOKMOBI"
struct.pack_into(">H",header,76,2)
record = bytearray(16+232)
struct.pack_into(">HHIHHHH",record,0,1,0,len(text),1,4096,0,0)
record[16:20] = b"MOBI"
record.extend(struct.pack(">4sII",b"EXTH",12,0))
for i,value in [(128,64),(20,232),(24,2),(28,65001),(32,421),(36,6),(40,0xffffffff),(80,1),(84,len(record)),(88,len(title)),(92,9),(104,6),(108,2),(244,0xffffffff)]:
    struct.pack_into(">I",record,i,value)
struct.pack_into(">HH",record,192,1,1)
record.extend(title+b"\0"*4)
records = struct.pack(">IIIIH",96,0,96+len(record),2,0)
(out/"North.mobi").write_bytes(header+records+record+text)

# Optional regeneration after building both Kindle outputs as described in TESTING.md.
if (out/"Legacy.mobi").exists() and (out/"Voyage.azw3").exists():
    import base64
    import gzip
    import json
    items = {}
    for key in ["North.mobi","Legacy.mobi","Voyage.azw3","Stones.pdf"]:
        items[key]= (out/key).read_bytes()
    with zipfile.ZipFile(out/"Prism.cbz") as book:
        for i in [1,2,10]:
            items[str(i)] = book.read(f"pages/{i}.png")
    with zipfile.ZipFile(out/"Island3.epub") as book:
        for letter in ["a","b"]:
            items[letter]=book.read(f"OPS/{letter}.xhtml")
    fixtures={k:base64.b64encode(gzip.compress(v,mtime=0)).decode() for k,v in items.items()}
    Path("tests/reader-books.json").write_text(json.dumps(fixtures,indent=2)+"\n", encoding="utf-8")
