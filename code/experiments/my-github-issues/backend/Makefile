current: dev

dev:
	cargo run

docker-build:
	docker build -t maguro .

docker-run:
	docker run -d -p 3000:3000 -p 2999:2999 maguro

install:
	cargo install --locked --force --path .

encrypt:
	gpg --output secret.gpg --armor --encrypt --recipient brew4k@gmail.com google-cloud-secrets.json

decrypt:
	gpg --output google-cloud-secrets.json --decrypt secret.gpg
