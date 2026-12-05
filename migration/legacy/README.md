# Transfer saved browser state

Open `/legacy-export` on the exact origin where you used the prototype, in the same browser profile. For example, if that address was `http://localhost:5173`, stop the old server and run this from the Realms checkout:

```sh
REALMS_BIND=127.0.0.1:5173 cargo run --locked -p realms-service
```

Open `http://localhost:5173/legacy-export` and choose **Download saved state**. The local page reads the complete `realms-design-study-v1` value. Scheme, hostname, port and browser profile all matter. A browser treats `localhost` and `127.0.0.1` as different origins.

Open `/transfer` on the Realms server that owns your destination database. Upload the file, review the counts, and check any unresolved references. Repeating the same import returns its receipt. Keep the original export until you have checked your drafts, notes, bookmarks and reading position.
