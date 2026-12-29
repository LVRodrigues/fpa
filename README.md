# FPA

Project Management using Function Points Analysis.

![GitHub](https://img.shields.io/github/license/LVRodrigues/apf-calc?logo=readdotcv)

![Static Badge](https://img.shields.io/badge/postgresql-19.0-blue?logo=postgresql)
![Static Badge](https://img.shields.io/badge/RLS-yellow)
![Static Badge](https://img.shields.io/badge/Multi_Tennant-yellow)

![Static Badge](https://img.shields.io/badge/keycloak-26.8.4-blue?logo=openid)
![Static Badge](https://img.shields.io/badge/SSO-yellow)
![Static Badge](https://img.shields.io/badge/OAuth_2.0-yellow)
![Static Badge](https://img.shields.io/badge/OpenID_Connect-yellow)
![Static Badge](https://img.shields.io/badge/Multi_Tennant-yellow)

![Static Badge](https://img.shields.io/badge/rust-1.100.1-blue?logo=rust)
![Static Badge](https://img.shields.io/badge/REST_API-yellow)
![Static Badge](https://img.shields.io/badge/Axum-yellow)
![Static Badge](https://img.shields.io/badge/Sea_ORM-yellow)
![Static Badge](https://img.shields.io/badge/OpenAPI-yellow)
![Static Badge](https://img.shields.io/badge/ReDOC-yellow)

![Static Badge](https://img.shields.io/badge/angular-22.2-blue?logo=angular)
![Static Badge](https://img.shields.io/badge/SAAS-yellow)
![Static Badge](https://img.shields.io/badge/NGXecharts-yellow)
![Static Badge](https://img.shields.io/badge/RSA-yellow)

![Static Badge](https://img.shields.io/badge/docker-27.4.0-blue?logo=docker) 

## Counting lifecycle

Each application boundary has its own history of measurements.

- **New application** — create a development count, register the delivered functions and finalize. FPA automatically generates the application baseline, excluding temporary conversion functions.
- **Existing application with no count history** — create and finalize a manual application count of the installed functions.
- **Application evolution** — create an enhancement count from a finalized application baseline. Register added, changed and removed functions, then finalize the enhancement. FPA generates the updated application baseline for the next enhancement.

A finalized application count is required for every new enhancement. The user selects the corresponding baseline version from the same boundary. Historical measurements remain available independently.

For example, an application of 22 FP undergoing a 3 FP change without a size variation and 9 FP of removal has a 12 FP enhancement and a resulting application size of 13 FP.

## Legal documents

Code Solver publishes one set of terms of service and one privacy policy for
all organizations. The `legal` schema holds the versions and translations.
Organization administrators and users read the same documents. Each person
records their own decisions within their tenant.

The public notice is available from the footer at `/en/privacy` and `/pt/privacy`.
Signed-in users must acknowledge the current notice and accept the required terms
of service before accessing projects or managing users. **My data** includes both histories.
See [legal document setup](database/README.md#legal-documents) for publication and migration.
Before publication, review the [processing record and retention rules](docs/lgpd/tratamento.md)
for the deployment and confirm the contact address. Follow the [incident response procedure](docs/lgpd/incidentes.md)
for suspected exposure of personal data.

# Useful Links

* [![Static Badge](https://img.shields.io/badge/User_Manual-blue)](https://github.com/LVRodrigues/apf-calc/wiki/User-Manual)

* [![Static Badge](https://img.shields.io/badge/Function_Point_Analisys-blue)](https://ifpug.org/ifpug-standards/fpa)
