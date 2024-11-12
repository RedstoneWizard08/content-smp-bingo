#!/bin/bash

docker buildx imagetools create -t \
    redstonewizard/content-smp-bingo:latest \
    ghcr.io/redstonewizard08/content-smp-bingo:latest
