FROM node:26.10-alpine AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build

FROM nginx:alpine
COPY --from=build /app/dist/fpa-client/browser/en/ /usr/share/nginx/html/en/
COPY --from=build /app/dist/fpa-client/browser/pt/ /usr/share/nginx/html/pt/
COPY nginx.conf /etc/nginx/conf.d/default.conf

EXPOSE 80
