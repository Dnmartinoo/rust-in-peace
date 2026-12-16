"""Generate fresh local TLS identities and random development passwords."""
import argparse
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent.parent

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--openssl', default='openssl')
    args = parser.parse_args()
    if not shutil.which(args.openssl):
        raise SystemExit('OpenSSL is required; add it to PATH or pass --openssl PATH.')
    outputs = [ROOT / '.env', ROOT / 'identity.p12', ROOT / 'agente/identity.p12']
    if any(p.exists() for p in outputs):
        raise SystemExit('Local configuration already exists; no files were overwritten.')
    password = secrets.token_urlsafe(32)
    admin = secrets.token_urlsafe(24)
    env = dict(os.environ, IDENTITY_PASSWORD=password)
    cert_dir = ROOT / '.local-certs'
    cert_dir.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=cert_dir) as temporary:
        temporary = Path(temporary)
        for label, output in [('backend', outputs[1]), ('agent', outputs[2])]:
            key, cert = temporary / (label + '.key'), temporary / (label + '.pem')
            subprocess.run([args.openssl, 'req', '-x509', '-newkey', 'rsa:2048',
                '-nodes', '-days', '30', '-subj', '/CN=rust-in-peace-' + label + '.localhost',
                '-keyout', str(key), '-out', str(cert)], check=True, capture_output=True)
            subprocess.run([args.openssl, 'pkcs12', '-export', '-inkey', str(key),
                '-in', str(cert), '-out', str(output), '-passout', 'env:IDENTITY_PASSWORD'],
                env=env, check=True, capture_output=True)
    example = (ROOT / '.env.example').read_text(encoding='utf-8')
    (ROOT / '.env').write_text(example.replace('IDENTITY_PASSWORD=\n',
        'IDENTITY_PASSWORD=' + password + '\n').replace('BOOTSTRAP_ADMIN_PASSWORD=\n',
        'BOOTSTRAP_ADMIN_PASSWORD=' + admin + '\n'), encoding='utf-8')
    print('Generated fresh identities and .env. Credentials were not printed.')
    print('The initial application username is root; its random password is in your local .env.')

if __name__ == '__main__':
    main()
