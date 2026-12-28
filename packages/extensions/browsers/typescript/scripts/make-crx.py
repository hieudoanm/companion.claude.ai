#!/usr/bin/env python3
"""Pack a Chromium extension directory into a self-signed CRX3 file.

Usage: make-crx.py <extension-dir> <output.crx> [key.pem]

Generates an ephemeral RSA key (stored next to the build output) when none
is provided, so the resulting .crx carries a real signature that Chrome can
verify — no Chrome Web Store signing required.
"""

import hashlib
import os
import struct
import subprocess
import sys
import tempfile
import zipfile


def varint(n: int) -> bytes:
    out = bytearray()
    while True:
        b = n & 0x7F
        n >>= 7
        if n:
            out.append(b | 0x80)
        else:
            out.append(b)
            return bytes(out)


def field_bytes(num: int, payload: bytes) -> bytes:
    return varint(num << 3 | 2) + varint(len(payload)) + payload


def field_str(num: int, text: str) -> bytes:
    return field_bytes(num, text.encode())


def run(args: list[str], **kwargs) -> subprocess.CompletedProcess:
    return subprocess.run(args, check=True, capture_output=True, **kwargs)


def ensure_key(path: str) -> None:
    if os.path.exists(path):
        return
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    run(["openssl", "genrsa", "-out", path, "2048"])


def public_key_der(key_path: str) -> bytes:
    with tempfile.NamedTemporaryFile(suffix=".der") as f:
        run(["openssl", "rsa", "-in", key_path, "-pubout", "-outform", "DER", "-out", f.name])
        return open(f.name, "rb").read()


def sign(data: bytes, key_path: str) -> bytes:
    with tempfile.NamedTemporaryFile() as f:
        f.write(data)
        f.flush()
        run(["openssl", "dgst", "-sha256", "-sign", key_path, "-out", f.name + ".sig", f.name])
        return open(f.name + ".sig", "rb").read()


def zip_dir(src: str) -> bytes:
    buf = tempfile.NamedTemporaryFile(suffix=".zip", delete=False)
    buf.close()
    try:
        with zipfile.ZipFile(buf.name, "w", zipfile.ZIP_DEFLATED) as zf:
            for root, _dirs, files in os.walk(src):
                for name in sorted(files):
                    full = os.path.join(root, name)
                    zf.write(full, os.path.relpath(full, src))
        with open(buf.name, "rb") as f:
            return f.read()
    finally:
        os.unlink(buf.name)


def main() -> None:
    if len(sys.argv) < 3:
        sys.exit("usage: make-crx.py <extension-dir> <output.crx> [key.pem]")
    src, out = sys.argv[1], sys.argv[2]
    key = sys.argv[3] if len(sys.argv) > 3 else os.path.join(
        os.path.dirname(out) or ".", ".crx-key.pem")
    ensure_key(key)

    archive = zip_dir(src)
    zip_hash = hashlib.sha256(archive).digest()

    # CrxFileHeader { sha256_hash }
    file_header = field_bytes(1, zip_hash)
    signature = sign(file_header, key)
    pub_der = public_key_der(key)
    crx_id = hashlib.sha256(pub_der).digest()[:16]

    # AsymmetricKeyProof { public_key, signature }
    proof = field_bytes(1, pub_der) + field_bytes(2, signature)
    # SignedData.proofs["sha256_with_rsa"] = proof  (map entry)
    map_entry = field_str(1, "sha256_with_rsa") + field_bytes(2, proof)
    signed_data = field_bytes(1, crx_id) + field_bytes(2, map_entry)
    # CrxHeader { signed_header_data, signatures }
    header = field_bytes(1, file_header) + field_bytes(2, signed_data)

    crx = b"Cr24" + struct.pack("<II", 3, len(header)) + header + archive
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    with open(out, "wb") as f:
        f.write(crx)
    print(f"wrote {out} ({len(crx)} bytes, key {key})")


if __name__ == "__main__":
    main()
