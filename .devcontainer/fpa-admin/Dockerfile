FROM rust:1.100.1-slim-trixie

RUN apt update \
    && apt install -y openssl ca-certificates git-flow git \
        zsh nano curl sudo g++ pkg-config libfontconfig-dev libxkbcommon-x11-dev \
        libwayland-client0 libwayland-cursor0 libwayland-egl1 \
        libvulkan1 mesa-vulkan-drivers fonts-dejavu-core \
    && apt clean \
    && rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*
	
RUN useradd -c 'VSCode Desenv User' -m -p vscode -s /bin/zsh vscode

ARG USERNAME=vscode
RUN echo $USERNAME ALL=\(root\) NOPASSWD:ALL > /etc/sudoers.d/$USERNAME \
    && chmod 0440 /etc/sudoers.d/$USERNAME
	
# Set `DEVCONTAINER` environment variable to help with orientation
ENV DEVCONTAINER=true

USER vscode
