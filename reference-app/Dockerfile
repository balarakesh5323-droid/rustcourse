# syntax=docker/dockerfile:1

FROM node:22-alpine AS builder
WORKDIR /workspace/reference-app

COPY reference-app/package.json reference-app/package-lock.json ./
RUN npm ci

COPY reference-app/ ./
COPY reference-content/ /workspace/reference-content/

RUN npm run validate:content && npm run build

FROM nginx:1.27-alpine AS runtime
COPY reference-app/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=builder /workspace/reference-app/dist /usr/share/nginx/html

EXPOSE 80

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD wget -qO- http://127.0.0.1/healthz || exit 1
