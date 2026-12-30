FROM rust:1-slim-bookworm AS build
WORKDIR /app

ARG TRUNK_VERSION=v0.22.3
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl tar gzip \
    && rm -rf /var/lib/apt/lists/* \
    && curl -fsSL "https://github.com/trunk-rs/trunk/releases/download/${TRUNK_VERSION}/trunk-x86_64-unknown-linux-gnu.tar.gz" | tar -xz -C /usr/local/bin \
    && rustup target add wasm32-unknown-unknown

ENV CARGO_BUILD_JOBS=1
ENV CARGO_TERM_COLOR=never

COPY . .
RUN trunk build --release --dist dist

FROM nginx:alpine
COPY --from=build /app/dist /usr/share/nginx/html
COPY favicon.svg favicon.ico /usr/share/nginx/html/
RUN printf 'server {\n    listen 80;\n    server_name _;\n    root /usr/share/nginx/html;\n    index index.html;\n\n    location /api/ {\n        proxy_pass http://host.docker.internal:3000/;\n        proxy_http_version 1.1;\n        proxy_set_header Host $host;\n        proxy_set_header X-Real-IP $remote_addr;\n        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;\n        proxy_set_header X-Forwarded-Proto $scheme;\n    }\n\n    location / {\n        try_files $uri /index.html;\n    }\n}\n' > /etc/nginx/conf.d/default.conf
EXPOSE 80
CMD ["nginx", "-g", "daemon off;"]
