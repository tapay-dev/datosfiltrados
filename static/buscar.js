// Búsqueda mientras se escribe en la portada. Es una mejora: sin JavaScript,
// el mismo formulario busca con Enter y el servidor arma la página igual.
// Pide la misma URL que pediría el formulario y cambia solo los resultados.
(() => {
  const form = document.querySelector('.barra-registro');
  const q = document.getElementById('q');
  const resultados = document.getElementById('resultados');
  const aviso = document.getElementById('aviso-busqueda');
  if (!form || !q || !resultados || !window.fetch || !window.DOMParser) return;

  // Lo que cambia con la búsqueda fuera de los resultados: los enlaces de las
  // pestañas y «Limpiar» conservan el texto buscado.
  const PARTES = ['.pestanas', '.acciones'];
  let espera = null;
  let pedido = null;

  const urlDelFormulario = () => {
    const params = new URLSearchParams();
    for (const [clave, valor] of new FormData(form)) {
      const v = String(valor).trim();
      if (v === '' || (clave === 'orden' && v === 'recientes')) continue;
      params.append(clave, v);
    }
    const texto = params.toString();
    return texto ? `/?${texto}` : '/';
  };

  const buscar = async () => {
    const url = urlDelFormulario();
    if (pedido) pedido.abort();
    const este = new AbortController();
    pedido = este;
    resultados.setAttribute('aria-busy', 'true');
    try {
      const respuesta = await fetch(url, { signal: este.signal, headers: { Accept: 'text/html' } });
      if (!respuesta.ok) throw new Error(String(respuesta.status));
      const doc = new DOMParser().parseFromString(await respuesta.text(), 'text/html');
      const nuevos = doc.getElementById('resultados');
      if (!nuevos) throw new Error('sin resultados');
      resultados.innerHTML = nuevos.innerHTML;
      for (const sel of PARTES) {
        const actual = document.querySelector(sel);
        const nueva = doc.querySelector(sel);
        if (actual && nueva) actual.innerHTML = nueva.innerHTML;
      }
      document.title = doc.title;
      history.replaceState(null, '', url);
      const estado = resultados.querySelector('.resultado, .vacio-titulo');
      aviso.textContent = estado ? estado.textContent.trim() : '';
    } catch (e) {
      // Si falla la red, el formulario sigue: Enter recarga la página entera.
      if (e.name !== 'AbortError') form.submit();
      return;
    } finally {
      if (pedido === este) resultados.removeAttribute('aria-busy');
    }
  };

  q.addEventListener('input', () => {
    clearTimeout(espera);
    espera = setTimeout(buscar, 220);
  });

  form.addEventListener('submit', (e) => {
    e.preventDefault();
    clearTimeout(espera);
    buscar();
  });
})();
