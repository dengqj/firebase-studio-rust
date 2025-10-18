#!/bin/sh
exec nix develop -c -- cargo "$@"