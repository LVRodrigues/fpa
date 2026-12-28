--===============================================================================
-- Initializing the database.
--===============================================================================

--===============================================================================
-- Database Version
--===============================================================================

INSERT INTO versions (version, name, major, minor, build, time)
VALUES (uuid_nil(), 'Database', 1, 0, 0, CURRENT_TIMESTAMP);

--===============================================================================
-- Tenants
--===============================================================================

INSERT INTO tenants (tenant, name, time, status, tier) VALUES 
    (uuid_nil(), 'Default', CURRENT_TIMESTAMP, 'ACTIVE', 'GOLD');

--===============================================================================
-- Users
--===============================================================================

INSERT INTO users ("user", tenant, time) VALUES
    (uuid_nil(), uuid_nil(), CURRENT_TIMESTAMP);

--===============================================================================
-- Termos de serviço e política de privacidade
--===============================================================================

BEGIN;

-- Seed existing tenants before enabling the trigger for future tenants.
SELECT seed_service_terms(tenant) FROM tenants;

CREATE TRIGGER initialize_service_terms AFTER INSERT ON tenants
    FOR EACH ROW EXECUTE FUNCTION initialize_service_terms();

SELECT publish_privacy_policy('1.0', statement_timestamp(),
$en$FPA uses personal data to manage access to your organization’s projects and keep a history of function point measurements.

Your data and your rights
After signing in, open My data in the header to view your account, correct your name and email, download your data in JSON format or request deletion. The download includes your profile, the projects you are responsible for, your history of terms of service acceptances and privacy notice acknowledgments and any pending deletion request.
Keep your request ID to follow up. Your account and projects remain available while the request is reviewed. Your organization may need to assign another person to your projects to preserve the measurement history.
You can also ask about sharing, object to processing or request anonymization of unnecessary data. Contact your organization or email FPA, even if you cannot sign in.
fpa@codesolver.com.br

How we use your data
We use your name, email, account ID, organization, registration date and access permissions to identify you, verify your email and manage access. We record the version and language of the terms of service you accept and the privacy notices you acknowledge, the date and time of each action, your account ID, organization and identity provider. Your browser stores session information to keep you signed in.
FPA links the person responsible for a project to its records. Members of the same organization can view and edit projects. Only organization administrators can create or delete projects and boundaries, or create or finalize counts. Avoid entering personal details in descriptions unless they are needed for the measurement.
For security and troubleshooting, access logs may include your IP address, user ID, time, request path and response status.

Who handles your data
Your organization decides how to use project data. Services that provide authentication, hosting and email process the information needed for those tasks. People who receive reports or exports can keep their own copies.
The legal basis depends on the purpose and your relationship with the organization. It may include performing a contract with you, a legitimate interest in protecting the service or a legal obligation to respond to your requests.

How long we keep your data
Account data is needed while you have access. Your organization sets the retention period for projects and their measurement history. Deletion requests remain on file during review. Records may be kept longer to comply with legal obligations or defend rights.
Log and backup retention depends on the service configuration. If a backup is restored, previously completed deletion requests must be applied again.$en$,
$pt$O FPA usa dados pessoais para gerenciar o acesso aos projetos da sua organização e manter o histórico de medições em pontos de função.

Seus dados e seus direitos
Após entrar no FPA, abra Meus dados no cabeçalho para consultar sua conta, corrigir seu nome e e-mail, baixar seus dados em formato JSON ou solicitar a exclusão. O arquivo inclui seu perfil, os projetos sob sua responsabilidade, o histórico de aceites dos termos de serviço e os registros de ciência do aviso de privacidade e a solicitação de exclusão em análise, se houver.
Guarde o protocolo para acompanhar a solicitação. Sua conta e seus projetos continuam disponíveis durante a análise. Para preservar o histórico de medições, sua organização pode precisar designar outra pessoa responsável pelos projetos.
Você também pode pedir informações sobre compartilhamento, opor-se ao tratamento ou solicitar a anonimização de dados desnecessários. Entre em contato com sua organização ou envie um e-mail ao FPA, mesmo que você não consiga entrar no sistema.
fpa@codesolver.com.br

Como usamos seus dados
Usamos seu nome, e-mail, identificador da conta, organização, data de cadastro e permissões para identificar você, confirmar seu e-mail e controlar o acesso. Registramos a versão e o idioma dos termos de serviço que você aceita e dos avisos de privacidade dos quais você declara ciência, a data e a hora de cada registro, o identificador da sua conta, sua organização e o provedor de identidade. Seu navegador armazena informações da sessão para manter você conectado.
O FPA vincula a pessoa responsável aos registros do projeto. Os membros da mesma organização podem consultar e editar projetos. Somente administradores da organização podem criar ou excluir projetos e fronteiras, e criar ou finalizar contagens. Evite incluir dados pessoais nas descrições, salvo quando forem necessários para a medição.
Para proteger o serviço e investigar falhas, os registros de acesso podem incluir seu endereço IP, identificador de usuário, horário, caminho da requisição e status da resposta.

Quem trata seus dados
Sua organização decide como usar os dados dos projetos. Os serviços de autenticação, hospedagem e envio de e-mails tratam as informações necessárias para essas atividades. Quem recebe relatórios ou arquivos exportados pode guardar cópias próprias.
A base legal depende da finalidade e da sua relação com a organização. Pode ser a execução de um contrato com você, o legítimo interesse em proteger o serviço ou a obrigação legal de atender às suas solicitações.

Por quanto tempo guardamos seus dados
Os dados da conta são necessários enquanto você tiver acesso. Sua organização define o prazo de guarda dos projetos e do histórico de medições. As solicitações de exclusão ficam registradas durante a análise. Alguns registros podem ser mantidos por mais tempo para cumprir obrigações legais ou defender direitos.
O prazo de guarda dos registros de acesso e das cópias de segurança depende da configuração do serviço. Se uma cópia for restaurada, as exclusões já concluídas devem ser reaplicadas.$pt$);

COMMIT;
