# Deployment

## Single-binary deployment

UI JavaScript, CSS, and SVG logos are embedded at compile time:

```text
include_bytes! -> read-only binary data -> handler returns Vec<u8>
```

There is no disk I/O and no CDN access at runtime. Copy one executable to the target machine:

```bash
cargo build --release
cp target/release/your_app /srv/your_app
```

You do not need to copy `assets/` or set a special working directory.

## Running

```bash
ROCKET_ADDRESS=0.0.0.0 ROCKET_PORT=8000 ./your_app
```

Rocket's usual configuration mechanisms (environment variables, `Rocket.toml`, Figment) continue to work.

Verify:

```bash
curl http://localhost:8000/openapi
curl http://localhost:8000/openapi/openapi.json
curl -I http://localhost:8000/openapi/assets/swagger/swagger-ui-bundle.js
```

The asset response should include `Content-Type: text/javascript`.

## Reverse proxy

A proxy must forward the whole `/openapi` prefix, including static assets:

```text
/openapi
/openapi/openapi.json
/openapi/<ui>
/openapi/assets/<ui>/<path>
```

Example Nginx configuration:

```nginx
location /openapi/ {
    proxy_pass http://127.0.0.1:8000/openapi/;
    proxy_set_header Host $host;
}
```

Proxying only the HTML pages but not `/openapi/assets/` results in blank pages or missing styles.

## Building without UIs

```toml
rocket-openapi = { version = "0.1", default-features = false }
```

No UI crate is compiled, producing the smallest binary. `/openapi` shows a notice and `/openapi/openapi.json` still works.

## Binary size

Assets are injected at compile time, so enabling more UIs increases binary size. All seven UIs add roughly 15 MB. Enable only the UIs you need if size matters.

## Access control

Documentation routes are unauthenticated by default. To restrict access in production, add authentication for `/openapi` at the reverse proxy or intercept those routes with a Rocket guard or fairing.

## Updating assets

After changing JS/CSS under `crates/rocket-openapi-<ui>/assets/`, rebuild the main program for the changes to take effect. Asset versions are recorded in the source comments of each UI crate.
