# syntax=docker/dockerfile:1
# datosfiltrados.cl: imagen de producción.
#   docker build -t datosfiltrados .
#   docker run -d -p 8787:8787 -v datosfiltrados:/app/datos datosfiltrados

FROM rust:1-slim-trixie AS compilacion
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY src src
COPY templates templates
COPY migrations migrations
# Las plantillas y las migraciones quedan dentro del binario.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked \
    && cp target/release/datosfiltrados /usr/local/bin/datosfiltrados

FROM debian:trixie-slim
RUN useradd --system --uid 10001 --home-dir /app --shell /usr/sbin/nologin datosfiltrados \
    && mkdir -p /app/datos \
    && chown datosfiltrados /app/datos
WORKDIR /app
COPY --from=compilacion /usr/local/bin/datosfiltrados /usr/local/bin/datosfiltrados
COPY static static

ENV DIRECCION=0.0.0.0:8787 \
    DATABASE_URL=sqlite:///app/datos/datosfiltrados.db \
    SITIO_URL=https://datosfiltrados.cl \
    RUST_LOG=datosfiltrados=info,tower_http=info

USER datosfiltrados
# La base de datos y los reportes de lectores: un volumen, para no perderlos al actualizar.
VOLUME /app/datos
EXPOSE 8787
CMD ["datosfiltrados"]
