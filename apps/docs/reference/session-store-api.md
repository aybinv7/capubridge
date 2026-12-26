# Session store API

A session store is an HTTP service that holds `.capu` archives uploaded from field devices so that Capubridge can browse and open them without a USB cable. This page specifies the minimal API a store must implement for Capubridge to act as a client.

Capubridge is a client of this API. It does not ship a server, does not host archives, and does not proxy uploads. The service, its storage, its authentication backend and its retention are owned by whoever operates it. A store is optional: archives opened from disk or pulled from a connected device never touch this API.

Status: proposed. Nothing here is implemented in a released Capubridge version.

## Conventions

- Base path `/v1`. A store may live under any prefix; the client is configured with the full base URL, for example `https://sessions.example/capu/v1`.
- TLS is required. The client refuses `http://` base URLs except `http://127.0.0.1` and `http://localhost` for local development.
- Authentication is a bearer token in the `Authorization` header on every request: `Authorization: Bearer <token>`. Tokens are never placed in the URL, the query string or a cookie. A store must reject a token passed as a query parameter with `400`, not accept it.
- Request and response bodies that are JSON use `Content-Type: application/json; charset=utf-8`.
- Timestamps are Unix epoch milliseconds as integers, matching `startedAt` in the manifest.
- Errors use one JSON shape:

```json
{ "error": { "code": "not_found", "message": "session 2026-09-14T09-41-03Z-7f3a does not exist" } }
```

| Status | `code`              | When                                                                 |
| ------ | ------------------- | -------------------------------------------------------------------- |
| 400    | `bad_request`       | Malformed query, malformed multipart, manifest fails validation      |
| 401    | `unauthorized`      | Missing or invalid token                                             |
| 403    | `forbidden`         | Token valid but not allowed for this device or operation             |
| 404    | `not_found`         | Unknown `sessionId`                                                  |
| 409    | `conflict`          | Upload with a `sessionId` that already exists with different content |
| 413    | `payload_too_large` | Archive exceeds the store's limit                                    |
| 415    | `unsupported_media` | Archive part is not `application/zip`                                |
| 429    | `rate_limited`      | Too many requests; `Retry-After` is set                              |

## Endpoints

### `GET /v1/sessions`

Lists sessions as manifest summaries, newest first by `startedAt`.

Query parameters, all optional:

| Parameter | Type    | Meaning                                                                                     |
| --------- | ------- | ------------------------------------------------------------------------------------------- |
| `device`  | string  | Filter on `device.appId` or `device.model` as indexed by the store; exact match.            |
| `since`   | integer | Only sessions with `startedAt >= since` (epoch ms).                                         |
| `limit`   | integer | Page size. Default `50`, maximum `200`. Values above the maximum are clamped, not rejected. |
| `cursor`  | string  | Opaque continuation token from a previous response.                                         |

Response `200`:

```json
{
  "sessions": [
    {
      "sessionId": "2026-09-14T09-41-03Z-7f3a",
      "label": "Report a problem",
      "startedAt": 1789384863000,
      "duration": 612340,
      "appPackage": "com.example.app",
      "targetUrl": "https://app.example/orders",
      "producer": {
        "name": "@cavulsqa/recorder",
        "version": "0.1.0",
        "platform": "android-webview"
      },
      "device": {
        "model": "SM-A155F",
        "osVersion": "14",
        "webviewVersion": "128.0.6613.127",
        "appId": "com.example.app",
        "appVersion": "3.2.1"
      },
      "incomplete": false,
      "missingTracks": [],
      "sizeBytes": 7340032,
      "uploadedAt": 1789385501000
    }
  ],
  "nextCursor": null
}
```

A summary is the manifest minus `version`, `tracks`, `databaseTracks` and `deviceSerial`, plus three store-owned fields: `incomplete` (boolean, `true` when the manifest has an `incomplete` block with any error or missing track), `sizeBytes` and `uploadedAt`. `missingTracks` is copied from `incomplete.missingTracks` or is `[]`. Every field name that also appears in the manifest keeps the manifest's name and type; see the [manifest keys](./capu-format#keys). The store must not invent summary fields from track content.

`nextCursor` is `null` on the last page.

### `GET /v1/sessions/{sessionId}`

Returns the archive bytes.

- `sessionId` is the manifest `sessionId`, URL-encoded. Because valid ids contain no `/`, `\` or `..`, a store can use the id directly as a storage key after applying the same validation as the Capubridge reader.
- Response `200` with `Content-Type: application/zip`, `Content-Length` set, and `Content-Disposition: attachment; filename="<sessionId>.capu"`.
- `ETag` should be a content hash so the client can cache. `If-None-Match` returning `304` is recommended.
- Range requests are optional. The client downloads the whole archive before opening it.

The client validates the downloaded archive with the same rules as a local file. A store that serves an archive whose `manifest.json` fails validation is reported to the user as a corrupt session, not a network error.

### `POST /v1/sessions`

Uploads one archive. Called by the device-side integration (the consuming app's sink), not by Capubridge.

Request `Content-Type: multipart/form-data` with exactly two parts, in this order:

| Part       | Content type       | Content                                                     |
| ---------- | ------------------ | ----------------------------------------------------------- |
| `manifest` | `application/json` | The same bytes as `manifest.json` inside the archive.       |
| `archive`  | `application/zip`  | The `.capu` bytes. `filename` should be `<sessionId>.capu`. |

The manifest is sent separately so the store can validate and index without unzipping the archive on the request path. The store must still verify, synchronously or asynchronously, that the `manifest.json` inside the archive is byte-identical to the part; a mismatch rejects with `400`.

The store validates the manifest with the rules in [validator rules](./capu-format#validator-rules): `version === 1`, `sessionId` passing `validate_session_id`, `label` string, `startedAt` and `duration` unsigned integers, `tracks` object. Unknown keys pass.

Responses:

- `201` with `Location: /v1/sessions/{sessionId}` and the summary object for the new session.
- `200` with the existing summary when the same `sessionId` is uploaded again with an identical archive hash (idempotent retry).
- `409` when the `sessionId` exists with different content. The store does not overwrite.
- `413` when the archive is over the limit. The limit is advertised in the error message.

Uploads are the only write operation. There is no update and no delete endpoint in this version; retention is a store policy, not a client action.

## Limits

| Limit              | Value                          | Rationale                                                                                     |
| ------------------ | ------------------------------ | --------------------------------------------------------------------------------------------- |
| Archive size       | 64 MiB per upload              | The recorder's default ring buffer is 10 minutes or 20 MiB; three times that leaves headroom. |
| Manifest part size | 64 KiB                         | A manifest is a few hundred bytes; anything larger is malformed.                              |
| List page          | 200 summaries                  | Capubridge renders the list virtualized and paginates with `cursor`.                          |
| Upload rate        | Store-defined, `429` on excess | Field devices retry with exponential backoff and respect `Retry-After`.                       |

A store may lower the archive limit. It must not raise the manifest limit, because a manifest beyond 64 KiB indicates an archive built outside the contract.

## Retention

The store, not Capubridge, decides how long archives live. Expectations a store must document to its operators:

- A default retention period, bounded. Recordings contain masked DOM snapshots, request bodies and console text, so treat them as personal data once they leave the device. Thirty days is a reasonable default; indefinite is not acceptable.
- Deletion after the period removes the archive and its summary. A deleted session returns `404`, never a tombstone with metadata.
- Access logging on `GET /v1/sessions/{sessionId}`, since each download is a copy of personal data.
- Token scoping. A token used by devices to upload should not be able to list or download. A token used by Capubridge to list and download should not be able to upload. The store may implement this as two token kinds or as per-token permissions; the API does not expose the mechanism.

Capubridge caches downloaded archives in its local sessions directory like any other opened file. Clearing that cache is the user's action in Capubridge and does not affect the store.

## Client behaviour

What Capubridge will do with this API once the client side is released:

- Stores the base URL and token in Settings. The token is kept in the OS credential store, not in a plain settings file, and never appears in logs or error messages.
- Lists sessions with `GET /v1/sessions` and shows the summaries in the session library next to local files, labelled with the store name and `producer.name`.
- Opens a session by downloading it with `GET /v1/sessions/{sessionId}`, validating it as a local archive, and replaying it through the existing view.
- Treats `401` and `403` as configuration errors surfaced in Settings, `404` as a stale list entry, `429` and `5xx` as retryable with backoff.
- Never uploads. Never deletes.

## Relationship to the format

This API moves archives; it does not interpret them beyond the manifest. Any archive valid under the [Capu archive format](./capu-format) can be stored, and any archive the store serves must open in Capubridge unchanged. When the format gains additive fields, the store passes them through in summaries and needs no change.
