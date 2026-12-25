# Set up First Chair

This guide takes you from a fork of this repository to a light that follows the snow. You need:

- A TP-Link Kasa plug that already works in the Kasa app
- A [Cloudflare](https://dash.cloudflare.com) account
- Your own copy of this repository on GitHub
- For step 1, a terminal with `curl` 7.82 or later and `jq`

**Never put a token, a password or a `deviceId` in the repository, an issue or a chat.**

## 1. Get the TP-Link token and device ID

First Chair never needs your TP-Link password. You log in once yourself, and give it only the access token.
This login has been used with an account that has no two-step verification.

Run these in one terminal window. The first command asks for your Kasa email, the second for your password,
which stays hidden:

```sh
printf 'Email: '; read -r TPLINK_EMAIL; export TPLINK_EMAIL
printf 'Password: '; read -rs TPLINK_PASSWORD; export TPLINK_PASSWORD; echo
```

Log in. This prints the access token, or TP-Link's error:

```sh
jq -n --arg id "$(uuidgen)" '{method: "login", params: {appType: "Kasa_Android",
    cloudUserName: env.TPLINK_EMAIL, cloudPassword: env.TPLINK_PASSWORD, terminalUUID: $id}}' |
  curl -sS https://wap.tplinkcloud.com/ --json @- | jq -r '.result.token // .'
```

List your plugs. Paste the token when asked. This prints the name and `deviceId` of each one:

```sh
printf 'Token: '; read -rs TPLINK_TOKEN; export TPLINK_TOKEN; echo
jq -n '{method: "getDeviceList", params: {token: env.TPLINK_TOKEN}}' |
  curl -sS https://wap.tplinkcloud.com/ --json @- |
  jq -r 'if .result then .result.deviceList[] | "\(.alias): \(.deviceId)" else . end'
```

Keep the token and the `deviceId` for step 3, and close the terminal window.

## 2. Create the Worker

In the [Cloudflare dashboard](https://dash.cloudflare.com), go to **Workers & Pages**:

1. Select **Create application**, then **Start with Hello World!** and **Get started**.
2. Name it `first-chair` exactly, and select **Deploy**. The first real deployment replaces its code and
   removes its public address.

## 3. Add its settings

Open **first-chair**, then **Settings**. Under **Variables and Secrets**, add these and select **Deploy**:

| Name | Type | Value |
| --- | --- | --- |
| `TPLINK_TOKEN` | Secret | The access token from step 1 |
| `TPLINK_DEVICE_ID_BRUNDAGE` | Secret | The `deviceId` of the light for Brundage, from step 1 |
| `SNOW_THRESHOLD_INCHES_BRUNDAGE` | Text | Inches of new snow that turn the light on, such as `3` or `4.5` |

Each resort has its own light and threshold. The names end in its id, in capitals and with `_` for `-`.

Deploying fails if a secret is missing. If a threshold is missing, the log shows `threshold_missing` at
every check, and the light stays as it is. You can change a threshold here at any time. The next check uses
it, and later deployments keep it.

## 4. Let GitHub deploy

1. In Cloudflare, open **first-chair**, then **Settings**. Under **Builds**, find **API token for external
   CI/CD** and select **Create token**. This token can deploy only this Worker. Leave **Git repository**
   unconnected, because Cloudflare would then deploy without waiting for our checks.
2. In the GitHub repository, go to **Settings**, **Secrets and variables**, **Actions**. Add these
   repository secrets:

   | Name | Value |
   | --- | --- |
   | `CLOUDFLARE_API_TOKEN` | The token you just created |
   | `CLOUDFLARE_ACCOUNT_ID` | Your account ID, shown in **Workers & Pages** |

3. Protect `main`, so that nothing is deployed without the checks. Go to **Settings**, **Rulesets**,
   **New ruleset**, **New branch ruleset**. Set it to **Active**, target the default branch, and require
   a pull request and the status check `check`. GitHub offers this for public repositories, and for private
   ones on a paid plan.
4. If the **Actions** tab of your fork says that workflows are off, turn them on.

Every merge to `main` now deploys, once all the checks pass. To deploy the first time, merge a pull request.

**Check that it works:** the **Actions** tab shows a green **deploy** job. After the next half hour between
4 AM and 5 PM Mountain Time, the logs of the Worker in Cloudflare show `snow_report`, followed by
`light_switched` or `light_unchanged`. [`architecture.md`](architecture.md#log-events) explains every event.

## 5. Get alerts

In the Cloudflare dashboard, open the **Issues** page, then **Automations**, and select **Add automation**.
Choose the occurrence threshold `1` and where to send the message. Add a second one for issues that come
back after a period without errors. Otherwise, the same problem is not announced again.

## When the token stops working

The log shows `tplink_token_invalid` at every check, and the light stays as it is.

1. Log in again as in step 1 to get a new token.
2. Edit `TPLINK_TOKEN` as in step 3. The next check uses it.
