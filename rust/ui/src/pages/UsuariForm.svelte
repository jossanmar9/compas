<script lang="ts">
  import { api, comError, type DadesUsuari } from '../lib/api';
  import { confirma } from '../lib/dialeg';
  import { t } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { app, avisa, avisaDesfer } from '../lib/sessio.svelte';
  import Camp from '../components/Camp.svelte';

  let { id }: { id: number | null } = $props();
  let u = $state<DadesUsuari>({ usuari: '', rol: 'administratiu', actiu: true, idioma: null, contrasenya: '', contrasenya2: '' });
  let error = $state<{ camp: string | null; missatge: string } | null>(null);

  $effect(() => {
    if (id) {
      api.usuaris().then((l) => {
        const f = l.find((x) => x.id === id);
        if (f) u = { id: f.id, usuari: f.usuari, rol: f.rol, actiu: f.actiu, idioma: f.idioma, contrasenya: '', contrasenya2: '' };
      });
    }
  });

  async function envia(e: SubmitEvent) {
    e.preventDefault();
    error = null;
    try {
      await api.desaUsuari($state.snapshot(u));
      avisa(t('desat'));
      app.estat = await api.estat();
      vesA('usuaris');
    } catch (err) {
      error = comError(err);
    }
  }

  async function elimina() {
    if (!id || !(await confirma(t('app.confirma_elimina_usuari')))) return;
    try {
      await api.eliminaUsuari(id);
      avisaDesfer(t('eliminat'));
      vesA('usuaris');
    } catch (err) {
      error = comError(err);
    }
  }

  const err = (camp: string) => (error?.camp === camp ? error.missatge : '');
</script>

<div class="cap-pagina">
  <div>
    <p class="tornar"><a href={enllac('usuaris')}>{t('menu.usuaris')}</a></p>
    <h1>{id ? t('app.edita_usuari') : t('app.nou_usuari')}</h1>
  </div>
  {#if id && id !== app.estat?.usuari?.id}
    <div class="accions"><button class="perill" onclick={elimina}>{t('elimina')}</button></div>
  {/if}
</div>

{#if error && (!error.camp || error.camp === 'rol')}<div class="avis error" role="alert">{error.missatge}</div>{/if}

<form onsubmit={envia} novalidate class="superficie">
  <div class="fila-camps">
    <Camp id="usuari" etiqueta={t('camp.usuari')} error={err('usuari')} obligatori>
      <input id="usuari" bind:value={u.usuari} autocapitalize="none" spellcheck="false" autocomplete="off" maxlength="40" aria-invalid={!!err('usuari')} />
    </Camp>
    <Camp id="rol" etiqueta={t('camp.rol')} ajuda={t('usuaris.rol_ajuda')}>
      <select id="rol" bind:value={u.rol}>
        {#each ['admin', 'administratiu', 'consultor'] as r}<option value={r}>{t('rol.' + r)}</option>{/each}
      </select>
    </Camp>
    <Camp id="idioma" etiqueta={t('camp.idioma')}>
      <select id="idioma" bind:value={u.idioma}>
        <option value={null}>{t('usuaris.idioma_defecte')}</option>
        <option value="ca">Valencià</option>
        <option value="es">Castellano</option>
      </select>
    </Camp>
  </div>
  <div class="fila-camps">
    <Camp id="contrasenya" etiqueta={id ? t('camp.contrasenya_nova') : t('camp.contrasenya')} error={err('contrasenya')} ajuda={id ? t('usuaris.contrasenya_buida') : t('err.contrasenya_curta', 8)} obligatori={!id}>
      <input id="contrasenya" type="password" bind:value={u.contrasenya} autocomplete="new-password" aria-invalid={!!err('contrasenya')} />
    </Camp>
    <Camp id="contrasenya2" etiqueta={t('camp.contrasenya2')} error={err('contrasenya2')}>
      <input id="contrasenya2" type="password" bind:value={u.contrasenya2} autocomplete="new-password" aria-invalid={!!err('contrasenya2')} />
    </Camp>
  </div>
  <label class="check"><input type="checkbox" bind:checked={u.actiu} /> {t('camp.actiu')}</label>
  <div class="botons">
    <button>{t('desa')}</button>
    <a class="boto secundari" href={enllac('usuaris')}>{t('cancel·la')}</a>
  </div>
</form>

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  form { max-width: 920px; }
  .botons { display: flex; gap: 12px; margin-top: 24px; flex-wrap: wrap; }
</style>
