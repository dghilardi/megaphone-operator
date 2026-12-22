[![Megaphone](https://dghilardi.github.io/megaphone-website/brand/v1/readme.png)](https://dghilardi.github.io/megaphone-website/)

# Megaphone Operator

[![Test Status](https://github.com/dghilardi/megaphone-operator/workflows/Tests/badge.svg?event=push)](https://github.com/dghilardi/megaphone-operator/actions)
[![Crate](https://img.shields.io/crates/v/megaphone-operator.svg)](https://crates.io/crates/megaphone-operator)
[![Docker](https://img.shields.io/docker/v/dghila/megaphone-operator?sort=semver)](https://hub.docker.com/r/dghila/megaphone-operator)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/dghilardi/megaphone-operator/blob/main/LICENSE)

Experimental Kubernetes operator for deploying and managing [Megaphone](https://github.com/dghilardi/megaphone) broker clusters from a `Megaphone` custom resource. It creates broker pods and their services, and tries to move virtual agents with open channels to other available brokers when replacing or removing a pod.

[Operator guide](https://dghilardi.github.io/megaphone-website/docs/#kubernetes-operator) · [Crates.io](https://crates.io/crates/megaphone-operator) · [Docker Hub](https://hub.docker.com/r/dghila/megaphone-operator) · [Source](https://github.com/dghilardi/megaphone-operator) · [Issues](https://github.com/dghilardi/megaphone-operator/issues)

## Quick start

Install the CRD, apply the sample cluster (which runs `dghila/megaphone:0.11.5`), and start the operator locally against your current `kubeconfig`:

```sh
kubectl apply -f kube/megaphone-crd.yml
kubectl wait --for=condition=Established --timeout=60s crd/megaphones.d71.dev
kubectl apply -f kube/megaphone-demo.yml
RUST_LOG=info cargo run --release --bin megaphone-operator
```

The container image is published as `dghila/megaphone-operator:0.9.8`. To regenerate the CRD after editing the spec, run:

```sh
cargo run --bin crdgen > kube/megaphone-crd.yml
```

## Limitations

- **Experimental**: this repository does not include a `Deployment` or RBAC manifests for running the operator in-cluster. See the [operator guide](https://dghilardi.github.io/megaphone-website/docs/#kubernetes-operator) for the permissions it requires.
- **Best-effort agent migration**: moving virtual agents with open channels off a terminating pod is best effort.
- **Broker channel model**: managed brokers keep events in memory only with no replay, and allow a single active reader per channel (with multiple logical streams per channel). Keep durable state on your backend and reopen a channel if one expires.

## License

Licensed under the [MIT License](https://github.com/dghilardi/megaphone-operator/blob/main/LICENSE).
