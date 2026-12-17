up:
	docker run \
		--name maguro-postgres \
		-p 5432:5432 \
		-e POSTGRES_USER=maguro-admin \
		-e POSTGRES_PASSWORD=changeit \
		--detach \
		postgres:alpine3.25 \
		> .latest

down:
	docker kill $(shell cat .latest)
	docker rm $(shell cat .latest)
