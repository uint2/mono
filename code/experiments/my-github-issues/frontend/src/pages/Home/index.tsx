import axios from "axios";
import "./style.css";
import {
  startRegistration,
  startAuthentication,
} from "@simplewebauthn/browser";
import { Header } from "../../components/Header";
import { map } from "nanostores";
import { useState } from "preact/hooks";

const USERNAME = "alice";

const SERVER_URL = "http://localhost:3000";

const register = async () => {
  const responseRegistrationOptions = await axios.post(
    SERVER_URL + "/register/start",
    { username: USERNAME },
    { headers: { "Content-Type": "application/json" } },
  );
  const attestationResponse = await startRegistration({
    optionsJSON: responseRegistrationOptions.data.publicKey,
  });
  console.log(attestationResponse);

  const responseVerifyRegistration = await axios.post(
    "http://localhost:3000/register/finish",
    { username: USERNAME, credential: attestationResponse },
    { headers: { "Content-Type": "application/json" } },
  );

  console.log(responseVerifyRegistration);
};

const login = async () => {
  const responseLoginChallenge = await axios.post(SERVER_URL + "/login/start");
  console.log(responseLoginChallenge);

  const authenticationResponse = await startAuthentication({
    optionsJSON: responseLoginChallenge.data.publicKey,
  });
  console.log(authenticationResponse);
  const responseAuthVerify = await axios.post(
    SERVER_URL + "/login/finish",
    authenticationResponse,
    { headers: { "Content-Type": "application/json" } },
  );
  console.log(responseAuthVerify);
};

function TextButton(props: { text: string }) {
  return (
    <div
      className="text-button"
      style={{
        border: "2px solid #4c566a",
        display: "inline-block",
        padding: "10px 18px",
        userSelect: "none",
      }}
    >
      {props.text}
    </div>
  );
}

/** The screen that a logged-in user sees. */
function AuthenticatedHome() {
  return <> </>;
}

/** The screen that a user that hasn't logged in will see. */
function LoginPage() {
  return (
    <div
      style={
        {
          // backgroundColor: "green"
        }
      }
    >
      <div style={{ display: "flex", flexDirection: "row" }}>
        <span>Username</span>
        <div style={{ width: "8px" }} />
        <input className="underline-input">hey</input>
      </div>
      <div style={{ height: "10px" }}></div>
      <TextButton text="Login with passkey" />
    </div>
  );
}

type AppState = {
  username: string;
};

export const $appState = map<AppState>({ username: "" });

export function Home() {
  const [username, setUsername] = useState("");
  const isLoggedIn = false;
  if (isLoggedIn) {
    return <AuthenticatedHome />;
  } else {
    return <LoginPage />;
  }
  // return (
  //   <>
  //     <Header />
  //     <div class="home">
  //       <button onClick={register}>register</button>
  //       <button onClick={login}>login</button>
  //       <div>hey</div>
  //     </div>
  //   </>
  // );
}
