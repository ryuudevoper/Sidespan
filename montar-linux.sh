#!/usr/bin/env bash
# Compila o Sidespan no Linux e junta o programa, o ícone e o atalho em pronto/Sidespan-linux-x64.
#   ./montar-linux.sh           compila com os recursos que já estão em pc/recursos
set -euo pipefail

r="$(cd "$(dirname "$0")" && pwd)"
(cd "$r/pc" && cargo build --release --locked)

d="$r/pronto/Sidespan-linux-x64"
rm -rf "$d"
mkdir -p "$d"
cp "$r/pc/target/release/sidespan" "$d/sidespan"
cp "$r/LICENSE" "$r/LICENCAS.txt" "$d/"
cp "$r/docs/imagens/sidespan.png" "$d/sidespan.png"

cat > "$d/sidespan.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Sidespan
Comment=Use an Android phone or tablet as a second monitor over USB
Exec=sidespan
Icon=sidespan
Terminal=false
Categories=Utility;
EOF

cat > "$d/instalar.sh" <<'EOF'
#!/usr/bin/env bash
# Instala o Sidespan na pasta do usuário: comando, atalho no menu e ícone.
set -euo pipefail
d="$(cd "$(dirname "$0")" && pwd)"
bin="$HOME/.local/bin"
mkdir -p "$bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/256x256/apps"
install -m755 "$d/sidespan" "$bin/sidespan"
install -m644 "$d/sidespan.png" "$HOME/.local/share/icons/hicolor/256x256/apps/sidespan.png"
sed "s|^Exec=.*|Exec=$bin/sidespan|" "$d/sidespan.desktop" > "$HOME/.local/share/applications/sidespan.desktop"
update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
echo "Pronto: $bin/sidespan e o atalho Sidespan no menu de aplicativos."
EOF
chmod +x "$d/instalar.sh"

tar -C "$r/pronto" -czf "$r/pronto/Sidespan-linux-x64.tar.gz" "Sidespan-linux-x64"
echo "Pronto: $d"
echo "Pacote: $r/pronto/Sidespan-linux-x64.tar.gz"
