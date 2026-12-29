import { App, type AppProps, Aspects, RemovalPolicies } from "aws-cdk-lib/core";
import { DenyLogGroupCreation } from "./deny-log-group-creation";

/** Scope log cleanup to the ephemeral test stacks, never to consumer apps. */
export function createScenarioApp(props?: AppProps): App {
  const app = new App(props);
  RemovalPolicies.of(app).destroy({ applyToResourceTypes: ["AWS::Logs::LogGroup"] });
  Aspects.of(app).add(new DenyLogGroupCreation());
  return app;
}
