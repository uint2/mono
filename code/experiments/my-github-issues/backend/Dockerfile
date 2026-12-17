FROM rust:alpine3.25

WORKDIR /usr/src/myapp
COPY . .

RUN cargo install --debug --path .

CMD ["maguro"]
