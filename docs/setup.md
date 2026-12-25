# Set up First Chair

You need a TP-Link Kasa plug that works in the Kasa app, and a Cloudflare account. Everything here works
in a browser.

**Never put a token, a password or a `deviceId` in this repository, an issue or a chat.**

## 1. Create the Worker

In the [Cloudflare dashboard](https://dash.cloudflare.com), go to **Workers & Pages**:

1. Select **Create application**, then **Start with Hello World!** and **Get started**.
2. Name it `first-chair` exactly, and select **Deploy**. The first real deployment replaces its code and
   removes its public address.

## 2. Add its settings

Open **first-chair**, then **Settings**. Under **Variables and Secrets**, add these and select **Deploy**:

| Name | Type | Value |
| --- | --- | --- |
| `TPLINK_TOKEN` | Secret | The access token from TP-Link's `login` request |
| `TPLINK_DEVICE_ID_BRUNDAGE` | Secret | The `deviceId` of Brundage's light, from the `getDeviceList` request |
| `SNOW_THRESHOLD_INCHES_BRUNDAGE` | Text | Inches of new snow that turn the light on, such as `3` or `4.5` |

Each resort has its own light and threshold. The names end in its id, in capitals and with `_` for `-`.

Deploying fails if a secret is missing. If a threshold is missing, the log shows `threshold_missing` at
every check, and the light stays as it is. You can change a threshold here at any time. The next check uses
it, and later deployments keep it.

## 3. Let GitHub deploy

1. In Cloudflare, open **first-chair**, then **Settings**. Under **Builds**, find **API token for external
   CI/CD** and select **Create token**. This token can deploy only this Worker. Leave **Git repository**
   unconnected, because Cloudflare would then deploy without waiting for our checks.
2. In the GitHub repository, go to **Settings**, **Secrets and variables**, **Actions**. Add these
   repository secrets:

| Name | Value |
| --- | --- |
| `CLOUDFLARE_API_TOKEN` | The token you just created |
| `CLOUDFLARE_ACCOUNT_ID` | Your account ID, shown in **Workers & Pages** |

Every merge to `main` now deploys, once all the checks pass.

## 4. Get alerts

In the Cloudflare dashboard, open the **Issues** page, then **Automations**, and select **Add automation**.
Choose the occurrence threshold `1` and where to send the message. Add a second one for issues that come
back after a period without errors. Otherwise, the same problem is not announced again.

## 5. Check the logs automatically

The "Check the logs" workflow looks for problems twice a day. It needs its own token, which can only read:

1. In Cloudflare, go to **Manage Account**, then **Account API Tokens**, and create a token.
2. Set its scope to **Specified Workers**, select `first-chair`, and choose the role **Metadata Read-Only**.
3. Add it to the GitHub repository's Actions secrets as `CLOUDFLARE_LOGS_TOKEN`.

To run it now, open **Actions** on GitHub, then **Check the logs**, then **Run workflow**. The run fails if
it finds a problem, and lists what it found.

### Let Claude open the logs

This lets Claude read every log line of this Worker while it troubleshoots, with the same kind of token.

1. In Cloudflare, create a second token with the same scope and role, so that you can remove either one
   without affecting the other.
2. In Claude, open the settings of the cloud environment that this project uses. Under **Network secrets**,
   save the token for the host `api.cloudflare.com`, so that the header reads
   `Authorization: Bearer <token>`. Claude can use it, but can't see it.
3. In the same settings, allow the domain `api.cloudflare.com`, and add your account ID as the environment
   variable `CLOUDFLARE_ACCOUNT_ID`.
4. Start a new session.

On your own computer, set `CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_LOGS_TOKEN` instead.

## When the token stops working

The log shows `tplink_token_invalid` at every check, and the light stays as it is.

1. Send TP-Link's `login` request again to get a new token.
2. Edit `TPLINK_TOKEN` as in step 2. The next check uses it.
