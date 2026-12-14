import axios from "axios";
import preactLogo from "../../assets/preact.svg";
import "./style.css";
import { startRegistration } from "@simplewebauthn/browser";
import type { PublicKeyCredentialCreationOptionsJSON } from "@simplewebauthn/browser";
import { generateRegistrationOptions } from "@simplewebauthn/server";

const USERNAME = "alice";

const generateOptions = async () => {
  const responseGenerationOption = await axios.post(
    "http://localhost:3000/register/start",
    { username: USERNAME },
    { headers: { "Content-Type": "application/json" } },
  );
  const attestationResponse = await startRegistration({
    optionsJSON: responseGenerationOption.data.publicKey,
  });
  console.log(attestationResponse);

  const responseVerifyRegistration = await axios.post(
    "http://localhost:3000/register/finish",
    { username: USERNAME, credential: attestationResponse },
    { headers: { "Content-Type": "application/json" } },
  );

  console.log(responseVerifyRegistration);
};

export function Home() {
  return (
    <div class="home">
      <button onClick={generateOptions}>login</button>
      <a href="https://preactjs.com" target="_blank">
        <img src={preactLogo} alt="Preact logo" height="160" width="160" />
      </a>
      <h1>Get Started building Vite-powered Preact Apps </h1>
      <section>
        <Resource
          title="Learn Preact"
          description="If you're new to Preact, try the interactive tutorial to learn important concepts"
          href="https://preactjs.com/tutorial"
        />
        <Resource
          title="Differences to React"
          description="If you're coming from React, you may want to check out our docs to see where Preact differs"
          href="https://preactjs.com/guide/v11/differences-to-react"
        />
        <Resource
          title="Learn Vite"
          description="To learn more about Vite and how you can customize it to fit your needs, take a look at their excellent documentation"
          href="https://vitejs.dev"
        />
      </section>
    </div>
  );
}

function Resource(props) {
  return (
    <a href={props.href} target="_blank" class="resource">
      <h2>{props.title}</h2>
      <p>{props.description}</p>
    </a>
  );
}
