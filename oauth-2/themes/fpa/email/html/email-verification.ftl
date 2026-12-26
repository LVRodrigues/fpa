<#ftl output_format="HTML" auto_esc=true>
<!DOCTYPE html>
<html lang="${locale.language}">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>${msg("emailVerificationSubject")}</title>
</head>
<body style="margin:0; background-color:#f5f4f1; font-family:Arial,sans-serif; color:#2c292a;">
    <table role="presentation" width="100%" cellspacing="0" cellpadding="0" border="0">
        <tr>
            <td align="center" style="padding:24px 12px;">
                <table role="presentation" width="100%" cellspacing="0" cellpadding="0" border="0"
                       style="max-width:560px; background-color:#ffffff; border-top:5px solid #d7a41f;">
                    <tr>
                        <td align="center" style="padding:28px 24px 16px; font-size:20px; font-weight:bold;">
                            <#if url??>
                                <img src="${url.resourcesUrl}/img/app-logo.png" width="64" height="64" alt=""
                                     style="display:block; margin:0 auto 10px; border:0;">
                            </#if>
                            ${msg("emailVerificationAppName")}
                        </td>
                    </tr>
                    <tr>
                        <td style="padding:12px 24px 28px; font-size:16px; line-height:1.5;">
                            <h1 style="margin:0 0 16px; font-size:24px; text-align:center;">${msg("emailVerificationTitle")}</h1>
                            <p style="margin:0 0 24px;">${msg("emailVerificationIntro")}</p>
                            <table role="presentation" align="center" cellspacing="0" cellpadding="0" border="0">
                                <tr>
                                    <td bgcolor="#795900" style="border-radius:6px; text-align:center;">
                                        <a href="${link}" style="display:inline-block; padding:14px 28px; color:#ffffff; font-weight:bold; text-decoration:none;">${msg("emailVerificationAction")}</a>
                                    </td>
                                </tr>
                            </table>
                            <p style="margin:16px 0 24px; text-align:center; font-size:14px;">${msg("emailVerificationExpiry", linkExpirationFormatter(linkExpiration))}</p>
                            <p style="margin:0 0 8px; font-size:14px;">${msg("emailVerificationFallback")}</p>
                            <a href="${link}" style="color:#795900; font-size:13px; word-break:break-all;">${link}</a>
                            <p style="margin:24px 0 0; padding-top:16px; border-top:1px solid #d9d9d9; font-size:14px; color:#5a5a5a;">${msg("emailVerificationIgnore")}</p>
                        </td>
                    </tr>
                    <tr>
                        <td align="center" bgcolor="#2c292a"
                            style="border-top:3px solid #d7a41f; padding:4px 12px; color:#d7a41f;">
                            <#if url??>
                                <img src="${url.resourcesUrl}/img/codesolver.png" width="220" height="60" alt="Code Solver"
                                     style="display:block; max-width:100%; height:auto; margin:0 auto; border:0;">
                            <#else>
                                Code Solver
                            </#if>
                        </td>
                    </tr>
                </table>
            </td>
        </tr>
    </table>
</body>
</html>
