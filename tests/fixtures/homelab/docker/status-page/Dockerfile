FROM --platform=$BUILDPLATFORM node:22 AS build
RUN npm ci && npm run build

FROM build AS test
RUN npm test

FROM docker.io/library/nginx:1.27
COPY --from=build /app/dist /usr/share/nginx/html
