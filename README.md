# Megaphone Operator

Kubernetes operator that runs a [Megaphone](https://github.com/dghilardi/megaphone) broker cluster from a `Megaphone` custom resource.
It creates the broker pods and their services, and tries to move virtual agents with open channels to other available brokers when it replaces or removes a pod.

**[Documentation](https://dghilardi.github.io/megaphone-website/docs/#kubernetes-operator)**

> **Experimental.** This repository does not include a Deployment or RBAC manifests for running the operator in a cluster.
> The documentation lists the permissions it needs.

## Quick start

```sh
kubectl apply -f kube/megaphone-crd.yml
kubectl wait --for=condition=Established --timeout=60s crd/megaphones.d71.dev
kubectl apply -f kube/megaphone-demo.yml
RUST_LOG=info cargo run --release --bin megaphone-operator   # runs in the foreground with your current kubeconfig
```

The operator image is published as `dghila/megaphone-operator`.
To regenerate the CRD after changing the spec, run `cargo run --bin crdgen > kube/megaphone-crd.yml`.
