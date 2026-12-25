# Set up the light

You need a TP-Link Kasa plug that works in the Kasa app, and a Cloudflare account.

## Secrets

These live only in Cloudflare. Never put them in this repository, an issue or a chat.

| Secret | What it is |
| --- | --- |
| `TPLINK_TOKEN` | The access token from TP-Link's `login` request |
| `TPLINK_DEVICE_ID_BRUNDAGE` | The `deviceId` of Brundage's light, from the `getDeviceList` request |

Each resort has its own `TPLINK_DEVICE_ID_<RESORT>`, with its id in capitals and `_` for `-`.

Run these commands on your own computer. Each one asks for the value, so it doesn't end up in your
command history.

```sh
npx wrangler secret put TPLINK_TOKEN
npx wrangler secret put TPLINK_DEVICE_ID_BRUNDAGE
```

`wrangler deploy` refuses to deploy until every secret is set.

## Threshold

`SNOW_THRESHOLD_INCHES_BRUNDAGE` is how many inches of new snow turn the light on, such as `3` or `4.5`.
It isn't secret. Set or change it in the Cloudflare dashboard:

1. Open **Workers & Pages**, then **first-chair**, then **Settings**.
2. Under **Variables and Secrets**, add the variable with the type **Text**, or edit it.
3. Select **Deploy**. The next check uses the new value.

Later deployments keep it. Until it is set, the log shows `threshold_missing` at every check and the
light stays as it is.

## When the token stops working

The log shows `tplink_token_invalid` at every check, and the light stays as it is.

1. Send TP-Link's `login` request again to get a new token.
2. Run `npx wrangler secret put TPLINK_TOKEN` and paste it. It takes effect at the next check.
