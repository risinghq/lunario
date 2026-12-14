// Google's own sign-in, in the browser. The token stays in memory and no server
// of ours sees it.

/** The "lunario" web client of the Cloud project every rising.sh app shares. */
const CLIENT_ID =
  "366344968940-f6dlsctgqh1v9t2pm9ne5vs7prnqabr8.apps.googleusercontent.com";
/** Reaches only the calendars this app makes. */
const SCOPE = "https://www.googleapis.com/auth/calendar.app.created";
const LIBRARY = "https://accounts.google.com/gsi/client";

export type Refusal = "closed" | "blocked" | "denied";

export class Refused extends Error {
  constructor(readonly why: Refusal) {
    super(why);
  }
}

interface Answer {
  access_token?: string;
  scope?: string;
}

interface Library {
  initTokenClient(config: {
    client_id: string;
    scope: string;
    include_granted_scopes: boolean;
    callback: (answer: Answer) => void;
    error_callback: (error: { type: string }) => void;
  }): { requestAccessToken(): void };
}

declare global {
  var google: { accounts: { oauth2: Library } } | undefined;
}

let loading: Promise<Library> | undefined;

/**
 * Loads the library. A browser opens Google's window only straight from a click,
 * so this runs before the reader reaches the button.
 */
export function prepare(): Promise<Library> {
  loading ??= new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src = LIBRARY;
    script.onload = () => resolve(google!.accounts.oauth2);
    script.onerror = () => {
      loading = undefined;
      script.remove();
      reject(new Error("Google's sign-in library did not load"));
    };
    document.head.append(script);
  });
  return loading;
}

export async function askAccess(): Promise<string> {
  const library = await prepare();
  return new Promise((resolve, reject) => {
    library
      .initTokenClient({
        client_id: CLIENT_ID,
        scope: SCOPE,
        // The Cloud project is shared, so by default the token would also carry
        // whatever the reader granted the other rising.sh apps.
        include_granted_scopes: false,
        callback: ({ access_token, scope }) => {
          // The reader can clear the box for the permission and still go on.
          if (access_token && scope?.split(" ").includes(SCOPE)) {
            resolve(access_token);
          } else {
            reject(new Refused("denied"));
          }
        },
        error_callback: ({ type }) =>
          reject(
            new Refused(type === "popup_failed_to_open" ? "blocked" : "closed"),
          ),
      })
      .requestAccessToken();
  });
}
