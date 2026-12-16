ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

sudo lsof -ti :9999 | xargs kill -9
sudo lsof -ti :9997 | xargs kill -9
sudo lsof -ti :9997 | xargs kill -9

cargo run &

osascript -e "tell application \"Terminal\" to do script \"cd '$ROOT_DIR/agente' && cargo run\""

cd "$ROOT_DIR/frontend"
cargo run