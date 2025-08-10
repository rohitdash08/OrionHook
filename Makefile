DOCKER_COMPOSE=docker compose -f docker-compose.yml

.PHONY: pull build test shell up down clean \
	native-install native-build native-test native-validator native-stop

pull:
	docker pull ghcr.io/coral-xyz/anchor:0.30.1

build:
	$(DOCKER_COMPOSE) run --rm anchor bash -lc 'anchor build'

test:
	$(DOCKER_COMPOSE) run --rm anchor bash -lc 'anchor build && anchor test -p relayer_verifier --skip-build && anchor test -p whitelist_hook --skip-build'

shell:
	$(DOCKER_COMPOSE) run --rm anchor bash -l

up:
	$(DOCKER_COMPOSE) up --remove-orphans

down:
	$(DOCKER_COMPOSE) down

clean:
	rm -rf rust/anchor/target || true

# -------- Native (non-Docker) workflow --------
# 1) native-install: installs Solana 1.17.x and Anchor CLI 0.30.1
# 2) native-validator: starts local validator (leave running in a separate terminal)
# 3) native-build/native-test: build and test the workspace

native-install:
	bash scripts/setup_native.sh

native-validator:
	bash scripts/run_validator.sh

native-build:
	cd rust/anchor && anchor build

native-test:
	cd rust/anchor && anchor test -p relayer_verifier --skip-build && anchor test -p whitelist_hook --skip-build
