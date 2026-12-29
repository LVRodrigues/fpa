FROM rust:1.100.1-slim-trixie AS builder
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl g++ pkg-config libfontconfig-dev libxkbcommon-x11-dev \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /usr/src
RUN rustup target add x86_64-unknown-linux-gnu

RUN USER=root cargo new fpa-admin
WORKDIR /usr/src/fpa-admin
COPY Cargo.toml Cargo.lock ./
RUN cargo build --release --locked

COPY src ./src
RUN cargo install --locked --target x86_64-unknown-linux-gnu --path .

FROM debian:stable-slim
RUN apt update \
    && apt install -y openssl ca-certificates libfontconfig1 libxkbcommon-x11-0 \
        libwayland-client0 libwayland-cursor0 libwayland-egl1 \
        libvulkan1 mesa-vulkan-drivers fonts-dejavu-core \
    && apt clean \
    && rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*
WORKDIR /usr/share/fpa
COPY --from=builder /usr/local/cargo/bin/fpa-admin .
COPY config.yaml config.yaml
RUN chmod +x /usr/share/fpa/fpa-admin
USER 1000
EXPOSE 5000
CMD ["./fpa-admin"]