# Capu archive format

A `.capu` file is the portable recording artifact Capubridge writes when a recording session stops and reads when a session is replayed. Since 2026-09 it is also a cross-repository contract: external producers such as `@cavulsqa/recorder` write the same archive on a device without a debugger attached, and Capubridge opens it through the existing replay view.

This page describes version 1 of the format as the Capubridge reader accepts it. Ground truth is `apps/desktop/src-tauri/src/commands/recording.rs` (validation, archive read and write) and `apps/desktop/src/types/replay.types.ts` (TypeScript shapes). When this page and those files disagree, the files win and this page has a bug.

## Archive layout

A `.capu` is a zip archive using deflate compression.

| Entry                        | Required | Content                                                         |
| ---------------------------- | -------- | --------------------------------------------------------------- |
| `manifest.json`              | Yes      | UTF-8 JSON, one `SessionManifest` object                        |
| `tracks/rrweb.ndjson`        | No       | DOM recording events                                            |
| `tracks/network.ndjson`      | No       | HTTP request lifecycles                                         |
| `tracks/console.ndjson`      | No       | Console messages                                                |
| `tracks/perf.ndjson`         | No       | Performance samples                                             |
| `tracks/databases.ndjson`    | No       | Storage events (Local Storage snapshots, table change markers)  |
| `artifacts/databases.sqlite` | No       | SQLite snapshot of IndexedDB and SQLite content with change log |

Rules the reader applies:

- Only the five track names above are read. `TRACK_NAMES` in the Rust reader is `["rrweb", "network", "console", "perf", "databases"]`; any other `tracks/*.ndjson` entry is ignored.
- A missing track entry is not an error. The manifest's `tracks` flags and `incomplete.missingTracks` describe what was intended and what was lost.
- Unknown zip entries at any path are ignored.
- A zip entry that exists but cannot be read fails the whole archive with `Corrupt <track> track entry`.
- `artifacts/databases.sqlite` is optional. Producers that cannot build it (anything without the Rust snapshot commands, which is every external producer today) omit it and use `tableChange` events in the databases track instead.

## Manifest

`manifest.json` is one JSON object. The TypeScript type is `SessionManifest`.

```typescript
interface SessionManifest {
  version: 1;
  sessionId: string;
  label: string;
  startedAt: number;
  duration: number;
  deviceSerial: string | null;
  targetUrl: string | null;
  appPackage: string | null;
  tracks: TrackConfig;
  databaseTracks?: DatabaseTrackConfig;
  incomplete?: {
    errors: string[];
    missingTracks: string[];
  };
  producer?: CapuProducer;
  device?: CapuDevice;
}

interface TrackConfig {
  rrweb: boolean;
  network: boolean;
  console: boolean;
  perf?: boolean;
  databases?: boolean;
}

interface DatabaseTrackConfig {
  localStorage: boolean;
  indexedDB?: boolean;
  localForage?: boolean;
  sqlite?: boolean;
}
```

### Keys

| Key              | Required | Type                        | Notes                                                                                                |
| ---------------- | -------- | --------------------------- | ---------------------------------------------------------------------------------------------------- |
| `version`        | Yes      | `1`                         | Only value accepted.                                                                                 |
| `sessionId`      | Yes      | `string`                    | File-system safe id, see validator rules. Also used as the archive's identity in every session list. |
| `label`          | Yes      | `string`                    | Human label shown in the session library. May be empty.                                              |
| `startedAt`      | Yes      | `number`                    | Unix epoch milliseconds. The origin of every `t` offset in every track.                              |
| `duration`       | Yes      | `number`                    | Milliseconds. Written when the session stops. `0` is accepted.                                       |
| `tracks`         | Yes      | `TrackConfig`               | Which tracks the producer intended to record. Must be an object; its keys are not validated.         |
| `deviceSerial`   | No       | `string \| null`            | ADB serial when recorded over ADB. External producers write `null`.                                  |
| `targetUrl`      | No       | `string \| null`            | URL of the recorded WebView at start.                                                                |
| `appPackage`     | No       | `string \| null`            | Android package name of the host app.                                                                |
| `databaseTracks` | No       | `DatabaseTrackConfig`       | Which storage engines the databases track covers.                                                    |
| `incomplete`     | No       | `{ errors, missingTracks }` | Present when any track failed or the session was recovered rather than stopped normally.             |
| `producer`       | No       | `CapuProducer`              | Additive, see below. Absent in archives Capubridge records itself before this field is written.      |
| `device`         | No       | `CapuDevice`                | Additive, see below.                                                                                 |

`deviceSerial`, `targetUrl` and `appPackage` are typed as non-optional in `SessionManifest` but the validator does not require them. Producers should write them explicitly as `null` rather than omitting them so the TypeScript reader never sees `undefined`.

### Validator rules

The Rust reader runs two checks before any track is read. Messages are quoted from `recording.rs`.

`validate_session_id`:

- Trimmed id must be non-empty: `session_id is empty — recording state is corrupted`.
- Must not contain `/`, `\`, or `..`: `Invalid session_id: <id>`.
- Must not start with `.`: `Invalid session_id (leading dot): <id>`.

`validate_manifest_json`:

- Body must parse as JSON: `Invalid recording manifest JSON: <error>`.
- Root must be an object: `Invalid recording manifest: expected an object`.
- `version` must be the unsigned integer `1`: `Invalid recording manifest: version must be 1`.
- `sessionId` must be a string equal to the id the reader expects. When opening an archive the reader takes that id from the manifest itself, so this check reduces to "must be a string": `Invalid recording manifest: sessionId does not match recording`.
- `label` must be a string, `startedAt` and `duration` must be unsigned integers (no negatives, no fractions), and `tracks` must be an object: `Invalid recording manifest: required fields are missing`.

No other key is inspected. Extra keys pass. This is what makes the additive fields below safe for the reader in every released version.

The TypeScript side re-checks the manifest after the Rust reader returns it (`parseReplayManifest` in `useReplaySession.ts`): `version === 1`, `sessionId` a non-empty string, `label` a string, `startedAt` and `duration` finite numbers with `duration >= 0`, `tracks` an object. Failure is reported as `Corrupt replay manifest: required fields are invalid`. The two validators agree on required keys; the Rust one is stricter on integer types.

### Additive fields

Written by external producers. Capubridge tolerates them today and will display them in the session library and replay header once the recorder ships. `replay.types.ts` declares both as inline object types on `SessionManifest`; they are named here only for readability.

```typescript
interface CapuProducer {
  name: string;
  version: string;
  platform: string;
}

interface CapuDevice {
  model: string | null;
  osVersion: string | null;
  webviewVersion: string | null;
  appId: string | null;
  appVersion: string | null;
}
```

| Key                     | Notes                                                                                                             |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `producer.name`         | Package name of the writer, for example `@cavulsqa/recorder`. Reserved for Capubridge's own writer: `capubridge`. |
| `producer.version`      | Writer version string.                                                                                            |
| `producer.platform`     | Runtime the writer ran in, for example `android-webview`, `desktop`.                                              |
| `device.model`          | Device model as reported by the runtime, or `null` when not observable.                                           |
| `device.osVersion`      | OS version string.                                                                                                |
| `device.webviewVersion` | Chromium WebView version, usually parsed from the user agent.                                                     |
| `device.appId`          | Host application id. Same value as `appPackage` on Android; kept separate for non-Android producers.              |
| `device.appVersion`     | Host application version.                                                                                         |

Example manifest written by a field recorder:

```json
{
  "version": 1,
  "sessionId": "2026-09-14T09-41-03Z-7f3a",
  "label": "Report a problem",
  "startedAt": 1789384863000,
  "duration": 612340,
  "deviceSerial": null,
  "targetUrl": "https://app.example/orders",
  "appPackage": "com.example.app",
  "tracks": { "rrweb": true, "network": true, "console": true, "perf": true, "databases": true },
  "databaseTracks": { "localStorage": true, "sqlite": true },
  "producer": { "name": "@cavulsqa/recorder", "version": "0.1.0", "platform": "android-webview" },
  "device": {
    "model": "SM-A155F",
    "osVersion": "14",
    "webviewVersion": "128.0.6613.127",
    "appId": "com.example.app",
    "appVersion": "3.2.1"
  }
}
```

## Event envelope

Every line in every track file is one JSON object with the same envelope, newline-terminated. Blank and whitespace-only lines are skipped. A line that does not parse as JSON, is not an object, has a non-finite `t`, or has no `data` key fails the whole track with `Corrupt <track> track at line <n>` (`parseReplayNdjson` in `useReplaySession.ts`). Producers must not write partial lines; finalize a segment before appending it.

```typescript
interface CapuEvent<T = unknown> {
  t: number;
  data: T;
}
```

- `t` is the offset in milliseconds from `manifest.startedAt`. Non-negative. Lines should be in non-decreasing `t` order within a track; the replay lanes sort by `t` before rendering, but a producer that writes out of order gets no guarantee beyond that.
- `data` is the track-specific payload described below. The key must be present; the reader checks presence, not shape, so an unknown payload reaches the lane that renders the track.

## Tracks

### rrweb

`data` is a raw rrweb event, passed through untouched. Capubridge records and replays with `rrweb` `2.0.0-alpha.4` (pinned in the workspace catalog). Producers must record with the same major version. A recording that does not start with a full snapshot (`type: 2`) cannot be replayed from its first event; ring-buffer producers must trim to the first full snapshot before writing.

Route changes are recorded as a custom event so the timeline can show navigation markers:

```javascript
rrweb.addCustomEvent("capu:route-change", { url });
```

Example line (full snapshot header elided):

```json
{
  "t": 0,
  "data": {
    "type": 4,
    "data": { "href": "https://app.example/orders", "width": 412, "height": 915 },
    "timestamp": 1789384863000
  }
}
```

### network

`data` is one request lifecycle. Capubridge writes one line per request once it reaches a terminal state; producers that stream may write a `pending` line followed by a `finished` or `failed` line with the same `requestId`. The network panel keeps the last line per `requestId` (`ReplayNetworkPanel.vue`); the network lane renders every line, so duplicate ids show as repeated markers there.

```typescript
type NetworkCapuEvent = CapuEvent<{
  requestId: string;
  url: string;
  method: string;
  status: number | null;
  resourceType: string;
  duration: number | null;
  transferSize: number;
  state: string;
  mimeType: string | null;
  requestHeaders: Record<string, string> | null;
  responseHeaders: Record<string, string> | null;
  requestBody: string | null;
  responseBody: string | null;
  responseBodyBase64: boolean;
  responseBodyError?: string | null;
  timing: NetworkCapuTiming | null;
  initiator: string | null;
}>;

interface NetworkCapuTiming {
  dnsStart: number;
  dnsEnd: number;
  connectStart: number;
  connectEnd: number;
  sslStart: number;
  sslEnd: number;
  sendStart: number;
  sendEnd: number;
  receiveHeadersEnd: number;
}
```

- `state` is one of `pending`, `finished`, `failed`.
- `resourceType` uses Chrome DevTools Protocol names (`Document`, `XHR`, `Fetch`, `Script`, `Image`, `Other`). Producers without CDP map `fetch()` to `Fetch` and `XMLHttpRequest` to `XHR`.
- `timing` follows `NetworkCapuTiming` in milliseconds relative to the request start, or is `null` when not observable. `-1` in a field means that phase did not occur.
- Bodies are capped at 512 KiB in Capubridge (`MAX_BODY_BYTES`). A body over the cap is stored as `null` with `responseBodyError` set. `responseBodyBase64` is `true` when `responseBody` is base64-encoded binary.
- Redaction is the producer's responsibility. Capubridge does not strip headers on read. The recorder redacts `authorization`, `cookie`, `set-cookie` and `x-api-key` by default and writes the placeholder value in place of the original.

Example line:

```json
{
  "t": 1840,
  "data": {
    "requestId": "r-17",
    "url": "https://api.example/v1/orders?page=1",
    "method": "GET",
    "status": 200,
    "resourceType": "Fetch",
    "duration": 312,
    "transferSize": 18432,
    "state": "finished",
    "mimeType": "application/json",
    "requestHeaders": { "accept": "application/json", "authorization": "<redacted>" },
    "responseHeaders": { "content-type": "application/json" },
    "requestBody": null,
    "responseBody": "{\"items\":[]}",
    "responseBodyBase64": false,
    "timing": null,
    "initiator": "fetch"
  }
}
```

### console

`data` is one console message. Groups are expressed with `id`, `parentId` and `isGroup`; a group-end message has `isGroup: true` and is matched by `parentId`.

```typescript
type ConsoleCapuEvent = CapuEvent<{
  level: string;
  text: string;
  source: string | null;
  line: number | null;
  id?: string;
  parentId?: string | null;
  isGroup?: boolean;
  groupCollapsed?: boolean;
  args?: ConsoleArgRecord[];
}>;

type ConsoleArgRecord =
  | { kind: "primitive"; text: string }
  | {
      kind: "object";
      description: string;
      subtype: string | null;
      properties: ConsolePropRecord[];
      overflow: boolean;
    };

interface ConsolePropRecord {
  name: string;
  value: ConsoleArgRecord;
}
```

- `level` is one of `log`, `info`, `warn`, `error`, `debug`. Uncaught exceptions are written as `error` with `source` set to the script URL when known.
- `args` is optional. When present, `text` is still the flattened rendering so a reader can display without walking `args`. Producers bound `args` serialization (the recorder uses depth 3, 64 properties, 2 KiB per string) and set `overflow: true` when they truncate.

Example line:

```json
{
  "t": 2210,
  "data": {
    "level": "warn",
    "text": "sync: retry 2/3 for orders",
    "source": "https://app.example/assets/sync.js",
    "line": 142,
    "args": [
      { "kind": "primitive", "text": "sync: retry 2/3 for orders" },
      {
        "kind": "object",
        "description": "Object",
        "subtype": null,
        "properties": [
          { "name": "table", "value": { "kind": "primitive", "text": "orders" } },
          { "name": "attempt", "value": { "kind": "primitive", "text": "2" } }
        ],
        "overflow": false
      }
    ]
  }
}
```

### perf

`data` is one `PerfCapuSample`. Capubridge samples on a 1 s timer while recording over ADB (`usePerfRecorder.ts`), filling the device-side fields from the ADB performance stream and the page-side fields from CDP `Performance.getMetrics`.

```typescript
interface PerfCapuSample {
  cpuTotal: number | null;
  cpuCores: Array<{ core: number; usage: number }> | null;
  memUsedPct: number | null;
  memUsedKb: number | null;
  memTotalKb: number | null;
  rxBps: number | null;
  txBps: number | null;
  batteryLevel: number | null;
  batteryCharging: boolean | null;
  batteryTemp: number | null;
  cpuTemp: number | null;
  jsHeapUsedMb: number | null;
  jsHeapTotalMb: number | null;
  domNodes: number | null;
}

type PerfCapuEvent = CapuEvent<PerfCapuSample>;
```

Every field is nullable. `cpuTemp`, `jsHeapUsedMb`, `jsHeapTotalMb` and `domNodes` were nullable from the first release. The device-side fields (`cpuTotal` through `batteryTemp`) became nullable for producers running inside the WebView with no ADB access, which can observe only `jsHeapUsedMb`, `jsHeapTotalMb` (from `performance.memory` where available), `domNodes`, and battery through the Battery Status API. The performance lane renders a gap for `null` rather than a zero.

Units: `cpuTotal` and `cpuCores[].usage` are percentages, `memUsedPct` a percentage, `memUsedKb` and `memTotalKb` kilobytes, `rxBps` and `txBps` bytes per second, `batteryLevel` a percentage, `batteryTemp` and `cpuTemp` degrees Celsius, heap fields mebibytes.

Example line from a field recorder:

```json
{
  "t": 3000,
  "data": {
    "cpuTotal": null,
    "cpuCores": null,
    "memUsedPct": null,
    "memUsedKb": null,
    "memTotalKb": null,
    "rxBps": null,
    "txBps": null,
    "batteryLevel": 63,
    "batteryCharging": false,
    "batteryTemp": null,
    "cpuTemp": null,
    "jsHeapUsedMb": 41.2,
    "jsHeapTotalMb": 64,
    "domNodes": 1873
  }
}
```

### databases

`data` is a discriminated union on `kind`.

```typescript
type DatabaseCapuEvent = CapuEvent<
  | {
      kind: "localStorage";
      origin: string;
      entries: LocalStorageReplayEntry[];
      reason: "initial" | "change" | "final";
    }
  | {
      kind: "tableChange";
      engine: "sqlite";
      table: string;
      type: "insert" | "update" | "delete" | "bulk";
      affectedRows: number | null;
      affectedIds: Array<string | number> | null;
      transactionId: string | null;
    }
>;

interface LocalStorageReplayEntry {
  key: string;
  value: string;
}
```

`localStorage` events are full snapshots of one origin's Local Storage. `reason` is `initial` for the snapshot at recording start, `change` for a snapshot taken after a mutation, `final` for the snapshot at stop. The replay panel shows the latest snapshot at or before the playhead.

`tableChange` events are markers, not content. They carry which table changed, how, and how many rows, so the timeline and databases panel can show write activity for engines whose content is not in `artifacts/databases.sqlite`. They never carry row data. `affectedRows` is `null` when the engine does not report a count, and `affectedIds` is `null` or empty when the producer cannot enumerate ids (for example a `bulk` clear). `transactionId` groups the changes of one transaction and is `null` for autocommit writes. The only `engine` value today is `sqlite`; IndexedDB content recorded over ADB continues to go through the SQLite artifact and its change log.

Example lines:

```json
{"t":0,"data":{"kind":"localStorage","origin":"https://app.example","entries":[{"key":"locale","value":"fr"},{"key":"lastSync","value":"1789384700000"}],"reason":"initial"}}
{"t":5120,"data":{"kind":"tableChange","engine":"sqlite","table":"orders","type":"update","affectedRows":1,"affectedIds":["ord_8812"],"transactionId":"tx-41"}}
```

## Compatibility promise

- `version` stays `1` for as long as an archive written today opens in a future Capubridge. A change that would break an existing reader bumps `version` and is a new format, not an amendment to this page.
- Changes to version 1 are additive only: new optional manifest keys, new optional fields inside track payloads, new `kind` values in the databases union. A reader that meets an unknown `kind` skips the event and reports it; it does not fail the archive.
- Existing fields do not change type, except from non-nullable to nullable, which is how `PerfCapuSample` was relaxed. Readers must treat every documented nullable field as possibly `null`.
- Unknown zip entries and unknown manifest keys are ignored by the reader. Producers may add their own entries under a vendor prefix (for example `vendor/<name>/`) without coordination, but nothing in Capubridge reads them.
- Capubridge's own writer targets the same rules. An archive Capubridge records is a valid input for any conforming reader, including a future version of the recorder's tooling.

## Producers

| Producer             | Since | Runtime                                          | Writes                                                                                                                                                              |
| -------------------- | ----- | ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Capubridge desktop   | 2.2.0 | Tauri, over ADB and CDP                          | All five tracks, `artifacts/databases.sqlite`, full `PerfCapuSample`. Does not write `producer` or `device` yet.                                                    |
| `@cavulsqa/recorder` | 0.1.0 | Inside the Android WebView, no debugger attached | `manifest.json` with `producer` and `device`, all five tracks, nullable device-side perf fields, `tableChange` events, no SQLite artifact. First external producer. |

`@cavulsqa/recorder` is a ring-buffer recorder for apps built from the cavulsqa template. It masks inputs by default, redacts credential headers, and finalizes an archive on demand ("report a problem") or on crash recovery at the next launch, in which case `incomplete.errors` contains `recovered after unexpected exit`. It produces bytes and hands them to an injected sink; upload, if any, is the consuming app's decision. Capubridge receives its archives by opening the file, by pulling it from a connected device, or, once a store exists, through the [session store API](./session-store-api).

Recordings contain personal data. Producers that ship archives off a device must keep masking on and retention bounded.
