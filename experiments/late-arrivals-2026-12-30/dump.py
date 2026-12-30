import sys, re, html, struct
import xml.etree.ElementTree as ET
posts = []
for _, el in ET.iterparse(sys.argv[1]):
    if el.tag == "row" and el.get("PostTypeId") in ("1", "2"):
        t = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", el.get("Body") or ""))).strip()
        if el.get("Title"): t = el.get("Title") + " " + t
        if len(t.encode()) >= 4: posts.append((el.get("CreationDate"), int(el.get("Id")), int(el.get("OwnerUserId") or -1), t.encode()))
    el.clear()
posts.sort()
with open(sys.argv[2], "wb") as f:
    for _, i, u, t in posts: f.write(struct.pack("<qqI", i, u, len(t)) + t)
print(len(posts))
