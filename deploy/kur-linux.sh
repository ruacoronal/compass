#!/bin/sh
# Compass'i systemd servisi olarak kurar.  sudo ./kur-linux.sh /srv/dosyalar [port]
set -eu
[ "$(id -u)" = 0 ] || { echo "sudo ile calistirin"; exit 1; }
ROOT="${1:?Kullanim: sudo ./kur-linux.sh KLASOR [port]}"; PORT="${2:-7860}"; USR="${SUDO_USER:-root}"
[ -d "$ROOT" ] || { echo "Klasor yok: $ROOT"; exit 1; }
case "$PORT" in *[!0-9]*|'') echo "Gecersiz port"; exit 1;; esac
case "$ROOT" in *['"%\']*) echo "Klasor yolunda desteklenmeyen karakter var"; exit 1;; esac
ROOT="$(cd "$ROOT" && pwd)"
install -m 755 "$(dirname "$0")/compass-server" /usr/local/bin/compass-server
install -d -m 700 -o "$USR" /var/lib/compass
printf 'Parola (en az 8 karakter): '; stty -echo 2>/dev/null || true; read -r PW; stty echo 2>/dev/null || true; echo
printf '%s\n' "$PW" | su -s /bin/sh "$USR" -c '/usr/local/bin/compass-server password --data /var/lib/compass'
cat > /etc/systemd/system/compass.service <<EOF
[Unit]
Description=Compass dosya gezgini
After=network-online.target
[Service]
User=$USR
ExecStart=/usr/local/bin/compass-server serve --port $PORT --data /var/lib/compass --root "$ROOT"
Restart=on-failure
NoNewPrivileges=yes
ProtectSystem=strict
ReadWritePaths="$ROOT" /var/lib/compass
PrivateTmp=yes
[Install]
WantedBy=multi-user.target
EOF
systemctl daemon-reload; systemctl enable compass; systemctl restart compass
echo "Hazir: http://$(hostname -I | cut -d' ' -f1):$PORT"
