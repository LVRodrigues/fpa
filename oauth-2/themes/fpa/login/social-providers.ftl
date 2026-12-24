<#macro show social>
  <div class="${properties.kcLoginMainFooterBand!}">
    <span class="${properties.kcLoginMainFooterBandItem!} ${properties.kcLoginMainFooterHelperText!}">
      ${msg("identity-provider-login-label")}
    </span>
  </div>
  <div id="kc-social-providers" class="${properties.kcFormSocialAccountSectionClass!}">
    <ul class="${properties.kcFormSocialAccountListClass!} <#if social.providers?size gt 3>${properties.kcFormSocialAccountListGridClass!}</#if>">
      <#list social.providers as provider>
        <#local label = provider.displayName>
        <#local icon = "">
        <#if provider.providerId == "google">
          <#local label = msg("fpaSignInWith", "Google")>
          <#local icon = "google.svg">
        <#elseif provider.providerId == "linkedin-openid-connect" || provider.providerId == "linkedin">
          <#local label = msg("fpaSignInWith", "LinkedIn")>
          <#local icon = "linkedin.svg">
        </#if>
        <li class="<#if social.providers?size gt 3>${properties.kcFormSocialAccountGridItem!}<#else>${properties.kcFormSocialAccountListItemClass!}</#if>">
          <a data-once-link data-disabled-class="${properties.kcFormSocialAccountListButtonDisabledClass!}"
             id="social-${provider.alias}" class="${properties.kcFormSocialAccountListButtonClass!}"
             href="${provider.loginUrl}" aria-label="${label}">
            <#if icon?has_content>
              <img src="${url.resourcesPath}/img/${icon}" alt="" width="20" height="20">
            <#elseif provider.iconClasses?has_content>
              <span class="${provider.iconClasses}" aria-hidden="true"></span>
            </#if>
            <span class="${properties.kcFormSocialAccountNameClass!}">${label}</span>
          </a>
        </li>
      </#list>
    </ul>
  </div>
</#macro>
