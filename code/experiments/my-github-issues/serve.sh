#!/bin/sh

rm -rf logs
mkdir logs

cd ./backend
cargo run >../logs/server.1 2>../logs/server.2 &
PID_SERVER=$!
cd ..

cd ./frontend
npm run dev >../logs/ui.1 2>../logs/ui.2 &
PID_UI=$!
cd ..

cleanup() {
  echo 'stopping servers'
  kill -9 $PID_UI
  kill -9 $PID_SERVER
}
trap cleanup EXIT INT

wait $PID_SERVER $PID_UI
