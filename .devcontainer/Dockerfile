FROM mcr.microsoft.com/devcontainers/rust:latest

# Allow newer Mesa from sid, but only when explicitly requested
RUN echo "deb http://deb.debian.org/debian sid main" > /etc/apt/sources.list.d/sid.list \
    && printf 'Package: *\nPin: release a=unstable\nPin-Priority: 100\n' > /etc/apt/preferences.d/sid

RUN apt-get update && export DEBIAN_FRONTEND=noninteractive \
    && apt-get -y install --no-install-recommends -t unstable \
        mesa-vulkan-drivers \
        libvulkan1 \
    && apt-get -y install --no-install-recommends \
        vulkan-tools \
        libwayland-client0 \
        libxkbcommon0 \
        xkb-data \
    && apt-get clean -y && rm -rf /var/lib/apt/lists/*
