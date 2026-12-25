# Set up Claude

Claude can work on this repository from the cloud: change the code, add a resort, or find out why the light
is wrong. This is optional, and separate from [running First Chair](setup.md).

You need a Claude plan with cloud sessions, and a GitHub account that can push to your copy of this
repository. Projects are in beta, so some accounts don't have them. Everything here also works in a single
cloud session at [claude.ai/code](https://claude.ai/code).

## 1. Create the cloud environment

The environment is the machine Claude works on: its tools, its network access and its secrets.

1. At [claude.ai/code](https://claude.ai/code), connect GitHub if you're asked to, and give the
   [Claude GitHub App](https://github.com/apps/claude) access to your copy of this repository.
2. On the screen for a new session, open the environment menu under the message box and select
   **New environment**. Name it `first-chair`.
3. Under **Network access**, choose **Limited**, keep **Allow package managers** on, and add these to
   **Allowed domains**:

   ```text
   brundage.com
   ```

   Claude uses it to compare a reading with the live page. Add the site of each resort you work on.
4. Under **Setup script**, paste this. It installs the build and test tools before Claude starts:

   ```bash
   #!/bin/bash
   if [ -d first-chair ]; then (cd first-chair && scripts/setup.sh); fi
   ```

   If your copy of the repository has another name, use that name in both places.
5. Select **Add environment**.

## 2. Create the project

A project keeps related work together. Each task gets its own thread, and each code change its own pull
request.

1. At [claude.ai/code](https://claude.ai/code), select **Projects**, then **New project**.
2. Name it, and add your copy of this repository under **Context**. Select **Create project**.
3. Open **Project settings**, then **Environment**, and choose `first-chair`.

Claude reads [`CLAUDE.md`](../CLAUDE.md) at the start of every thread, so the project needs no instructions
of its own. The skills in [`.claude/skills/`](../.claude/skills/) are available too. The hooks in
`.claude/settings.json` don't run in project threads. The git hooks and GitHub run the same checks there.

**Check that it works:** ask Claude to run `scripts/check.sh`. It ends with "All checks passed."

## 3. Let Claude open the logs

This lets Claude read every log line of the Worker, and nothing else in Cloudflare. Set up
[First Chair on Cloudflare](setup.md) first.

1. In Cloudflare, go to **Manage Account**, then **Account API Tokens**, and create a token. Set its scope to
   **Specified Workers**, select `first-chair`, and choose the role **Metadata Read-Only**.
2. In Claude, open the `first-chair` environment for editing. Under **Network secrets**, select **Add secret**
   and fill in the form:

   | Field | Value |
   | --- | --- |
   | **Allowed websites** | `api.cloudflare.com` |
   | **Custom headers** | Keep `Authorization` and `Bearer`, and paste the token as the value |

   Claude can use the token, but can't see it.
3. In the same environment, under **Environment variables**, add your Cloudflare account ID and save:

   ```text
   CLOUDFLARE_ACCOUNT_ID=your-account-id
   ```

4. Start a new thread, so that it gets the variable.

**Check that it works:** ask Claude to check the logs.

To read the logs on your own computer instead, set `CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_LOGS_TOKEN` in your
terminal, and run `npm run logs`.

## What to ask

| Ask | What happens |
| --- | --- |
| "Add this resort", with the link to its snow report and a threshold | Claude follows [`onboard-resort`](../.claude/skills/onboard-resort/SKILL.md) and opens a pull request |
| "Why is the light off?" or "Check the logs" | Claude follows [`check-logs`](../.claude/skills/check-logs/SKILL.md) and reports what it found |

Never give Claude the TP-Link token, your password or the `deviceId`. It doesn't need them.
