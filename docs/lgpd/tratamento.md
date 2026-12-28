# Registro das operações de tratamento do FPA

Este registro descreve o FPA e seus serviços de apoio. A organização que decide as finalidades de uso dos projetos atua como controladora desse tratamento. Quem executa as instruções da controladora atua como operador. A entidade que decide usar dados para uma finalidade própria, como a segurança de sua infraestrutura, deve avaliar sua responsabilidade por essa operação.

## Informações a confirmar por implantação

O responsável pela implantação deve manter uma versão aprovada deste registro em local de acesso restrito. Antes da publicação, preencher os itens abaixo e conferir o [aviso de privacidade](../../database/setup/011-populate.sql) nos dois idiomas.

- Identificar a razão social e o contato de cada controlador, o encarregado quando aplicável, os operadores e os responsáveis pela triagem e resposta. Confirmar que a caixa `fpa@codesolver.com.br` recebe pedidos e tem equipe responsável. O endereço vem da configuração de envio de e-mails. Para substituí-lo, publicar uma nova versão nos dois idiomas conforme as [instruções de publicação](../../database/README.md#privacy-policy).
- Confirmar as bases legais, os prazos e os destinatários por operação. Registrar os países de processamento, inclusive de suporte e backups. Para transferências internacionais, documentar o mecanismo aplicável e atualizar o aviso.
- Registrar a data, o responsável pela aprovação e a próxima revisão. Revisar sempre que mudar a finalidade, o contrato, o fornecedor ou a configuração de armazenamento.

## Operações e bases legais

As bases abaixo são propostas para validação pelo controlador. A execução de contrato exige que o titular seja parte do contrato ou que a medida pré-contratual tenha sido solicitada por ele. Para legítimo interesse, documentar finalidade, necessidade, expectativas do titular, impacto e salvaguardas. Verificar separadamente a base para dados sensíveis.

| Operação e finalidade | Titulares, origem e dados | Destinatários | Base a avaliar |
| --- | --- | --- | --- |
| Cadastro, autenticação e controle de acesso | Usuários. Cadastro no serviço de identidade, nome, e-mail, verificação, identificador, organização, papéis e sessão. O primeiro acesso à API cria o vínculo e a data de cadastro no FPA. | Serviço de identidade, serviço de e-mail para verificação, navegador do usuário e API. | Art. 7º, V, quando houver contrato com o titular. Para acesso de colaboradores, avaliar o art. 7º, IX. |
| Registro de ciência do aviso de privacidade | Usuários. O FPA registra o identificador do usuário, a organização, o emissor do token, a data e a hora da ciência e a referência ao texto apresentado, com versão, idioma e hash. | Titular e equipe autorizada do controlador. | Validar a base aplicável ao registro com o controlador. |
| Controle de aceite dos termos de serviço | Usuários. O FPA registra o identificador do usuário, a organização, o emissor do token, a data e a hora do aceite e a referência ao texto apresentado, com versão, idioma e hash. | Titular e equipe autorizada do controlador. | Avaliar o art. 7º, V ou IX conforme a relação com o usuário e a finalidade do registro. |
| Gestão de projetos e histórico de medições | Responsáveis e pessoas eventualmente citadas pelos usuários. Identificador do responsável, nomes, descrições, funções, parâmetros e medições. | Membros da organização, administradores e destinatários de relatórios escolhidos pelos usuários. | Art. 7º, V ou IX, conforme a relação e a necessidade de manter o histórico. |
| Atendimento aos titulares | Titular ou representante. Perfil, referências dos projetos, protocolo, data do pedido, comunicações e decisão. | Titular, equipe autorizada do controlador e operadores necessários à execução. | Art. 7º, II, para atender às obrigações dos arts. 18 e 19. |
| Segurança e diagnóstico | Visitantes e usuários. O Nginx registra IP, horário, método, caminho, status e tamanho da resposta. A API registra identificadores da requisição e do usuário quando disponível, horário, método e caminho. | Equipe autorizada de operação e segurança e prestadores de infraestrutura. | Art. 7º, IX, para segurança e diagnóstico. Verificar obrigações específicas de guarda antes de aplicar o art. 7º, II. |
| Continuidade e recuperação | Titulares dos registros copiados. Dados dos bancos e configurações incluídos na rotina de backup da implantação. | Equipe autorizada de recuperação e prestador de armazenamento, se contratado. | Base da operação original e necessidade de recuperação. Documentar a finalidade da cópia. |
| Gestão de incidentes | Pessoas afetadas e contatos de resposta. Categorias de dados atingidos, evidências, avaliação, providências e comunicações. | Equipe de resposta, controlador, operadores envolvidos e, quando cabível, ANPD e titulares. | Art. 7º, II, para cumprir os deveres de segurança, registro e comunicação. |

O navegador também pode consultar o Google Fonts para carregar fontes e ícones, expondo o IP e informações da requisição ao provedor. Verificar o tráfego da versão implantada e registrar o destinatário e a base aplicável se houver chamadas externas.

## Responsabilidades contratuais

Anexar ao contrato a lista de operações, finalidades, categorias de dados, bases, prazos e partes responsáveis. Para cada operação, indicar quem decide, quem executa e quem responde ao titular. Documentar instruções de uso, aprovação de suboperadores, locais de tratamento, medidas de segurança e evidências de cumprimento.

Prever comunicação imediata de incidentes pelo operador ao controlador, com contatos de plantão, atualização das evidências e apoio à comunicação. Definir como atender pedidos, devolver ou eliminar dados no encerramento, tratar cópias remanescentes e comprovar a execução. Registrar em separado as finalidades próprias de cada parte.

## Retenção e descarte

Os critérios abaixo orientam a operação. O controlador deve fixar os intervalos de revisão e os limites de guarda por implantação. O FPA não executa uma rotina geral de expurgo. Registrar a data de início, o prazo ou evento de encerramento, a justificativa, o responsável e a evidência de descarte. Reavaliar as exceções quando terminar a obrigação ou a necessidade de defesa de direitos.

| Registro | Critério de revisão e destino |
| --- | --- |
| Conta e acesso | Ao encerrar o acesso, revogar sessões e credenciais. Rever os vínculos e eliminar os dados dispensáveis no serviço de identidade e no FPA. A configuração de referência usa tokens de acesso de 5 minutos e expiração de sessões offline após 30 dias de inatividade. |
| Projetos e medições | Revisar no encerramento do projeto ou do contrato. Preservar apenas o histórico necessário pelo período aprovado. Transferir a responsabilidade quando cabível, remover identificadores dispensáveis e revisar campos livres. |
| Aceites dos termos de serviço e registros de ciência do aviso de privacidade | Definir o prazo de conservação por implantação. Ao encerrar a conta, revisar a necessidade de manter o registro e tratar o vínculo com o usuário antes de apagar o cadastro. |
| Pedidos dos titulares | Manter o protocolo enquanto houver análise. Após a resposta, retirar o pedido da fila em procedimento autorizado e guardar apenas a evidência necessária pelo prazo definido pelo controlador. |
| Logs | Definir rotação e expiração no Nginx, runtime, serviço de identidade e coletores. Verificar também arquivos anteriores à redução dos logs, restringir acesso e eliminar cópias vencidas. |
| Backups | Fixar o ciclo de substituição e a data de expiração de cada cópia. Restringir o acesso e registrar exclusões pendentes de propagação. Após restauração, reaplicar as exclusões e validar o resultado antes de liberar o acesso. |
| Incidentes | Guardar o registro por pelo menos cinco anos da data do registro, inclusive sem comunicação externa. Aplicar prazo maior se exigido. |

## Atendimento e execução de pedidos

1. Receber pedidos em **Meus dados**, pelo contato do aviso ou pela organização. Registrar a data, o escopo e o protocolo em canal restrito. Verificar identidade e representação com o mínimo de dados. Encaminhar ao controlador competente.
2. Para confirmação ou acesso, fornecer a resposta simplificada de imediato ou a declaração completa em até 15 dias do pedido, observadas as regras específicas aplicáveis. Informar origem, critérios e finalidades. A exportação do FPA cobre perfil, referências dos projetos sob responsabilidade, histórico de aceites dos termos de serviço, registros de ciência do aviso de privacidade e pedido pendente. Consultar também os serviços e registros pertinentes ao pedido.
3. Para exclusão, consultar a [fila por organização](../../database/README.md#personal-data-deletion-requests). Verificar dependências, base de conservação e possibilidade de correção, bloqueio ou anonimização. A troca do responsável não anonimiza descrições nem cópias. Registrar a decisão e comunicar a justificativa ao titular.
4. Coordenar a execução com os operadores. Se a conta for encerrada, impedir novo acesso antes de remover o cadastro, pois a API recria usuários no primeiro acesso. Tratar os projetos vinculados, os aceites dos termos de serviço, os registros de ciência do aviso de privacidade e o pedido antes de excluir o usuário. Conferir os vínculos e a organização em transação autorizada. Propagar a decisão aos destinatários pertinentes e controlar as cópias de segurança.
5. Responder pelo canal verificado, confirmar o resultado e registrar a data de conclusão. Para incidentes, seguir o [procedimento de resposta](incidentes.md).

Referência normativa [LGPD, arts. 6º a 11, 15 a 19, 33, 37 a 39 e 46 a 49](https://www.planalto.gov.br/ccivil_03/_ato2015-2018/2018/lei/l13709compilado.htm).
