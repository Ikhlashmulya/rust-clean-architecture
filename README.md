# rust-clean-architecture
This is a project structure template following clean architecture for Rust REST API projects.

list library/tool has been used in this project
- [axum](https://github.com/tokio-rs/axum) - web framework
- [tokio](https://github.com/tokio-rs/tokio) - async runtime
- [sqlx](https://github.com/launchbadge/sqlx) - async SQL toolkit and database migration
- [serde](https://github.com/serde-rs/serde) - serialization and deserialization
- [validator](https://github.com/Keats/validator) - struct and field validation
- [jsonwebtoken](https://github.com/Keats/jsonwebtoken) - JWT authentication
- [bcrypt](https://github.com/Keats/rust-bcrypt) - password hashing
- [dotenvy](https://github.com/allan2/dotenvy) - load environment variables from `.env`
- [tracing](https://github.com/tokio-rs/tracing) - structured logging
- [async-trait](https://github.com/dtolnay/async-trait) - async methods in traits

and here's the explanation of the project structure:

- **migrations** : This directory contains SQL database migration files managed with `sqlx-cli`.
- **src** : This directory contains the main application source code.
  - **domain** : This directory contains the domain entity definitions.
  - **application** : This directory contains business logic and contracts, organized into `dto`, `repository` (trait interfaces), `messaging` (publisher interfaces and events), `usecase`, and `error`.
  - **infrastructure** : This directory contains the framework and driver layer in clean architecture, such as database connection pool, logger, security (JWT & bcrypt), server setup, and PostgreSQL repository implementations.
  - **delivery** : This directory contains code related to HTTP delivery, including `controller`, `middleware`, `routes`, `dto` (response wrappers), and error mapping.
  - **main.rs** : The main entry point of the application where dependencies are wired and the server is started.

## Install
```
git clone https://github.com/Ikhlashmulya/rust-clean-architecture.git
```

```
rm -rf .git/
```

```
cp .env.example .env
```

## Database
```
docker compose up -d
```

## Database Migration

Install `sqlx-cli`:
```
cargo install sqlx-cli --no-default-features --features postgres
```

### Create
```
sqlx migrate add create_table_users
```

### Up
```
sqlx migrate run
```

### Down
```
sqlx migrate revert
```

## Run
```
cargo run
```

## RabbitMQ

`docker compose up -d` starts RabbitMQ alongside PostgreSQL. Configure the
`RABBITMQ_*` variables in `.env` (see `.env.example`). Open the management UI at
http://localhost:15672 using `RABBITMQ_USER` and `RABBITMQ_PASSWORD`.

After a user is saved, the usecase publishes JSON to the durable `users` topic
exchange with routing key `user.created`. A durable `user.created` queue is bound
to this key, so events are retained before a consumer connects. Payload example:

```json
{"username":"alice","name":"Alice"}
```

Passwords are excluded. Messages are persistent and publication waits for the
broker acknowledgement. Startup fails if RabbitMQ cannot be initialized.
A publish failure returns an API error; the database insert has already committed.
Database writes and message publication are not atomic; guaranteed delivery across
failures requires a transactional outbox.

The publisher contract lives in `application/messaging/user_publisher.rs`; its
RabbitMQ implementation lives in `infrastructure/messaging/rabbitmq_user_publisher.rs`.
