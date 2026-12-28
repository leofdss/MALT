FROM quay.io/toolbx/ubuntu-toolbox:26.04

RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
