/**
 * texcraft PDF Preview
 * TypeScript viewer with PDF.js and WebSocket live reload
 */

declare const pdfjsLib: any;

interface PDFDocument {
    numPages: number;
    getPage(pageNum: number): Promise<PDFPage>;
}

interface PDFPage {
    getViewport(params: { scale: number }): PDFViewport;
    render(params: { canvasContext: CanvasRenderingContext2D; viewport: PDFViewport }): { promise: Promise<void> };
}

interface PDFViewport {
    width: number;
    height: number;
}

class PDFPreview {
    private pdfDoc: PDFDocument | null = null;
    private currentPage: number = 1;
    private scale: number = 1.0;
    private ws: WebSocket | null = null;
    private scrollPosition: number = 0;
    private isLoading: boolean = false;

    // DOM elements
    private container: HTMLElement;
    private loadingOverlay: HTMLElement;
    private errorOverlay: HTMLElement;
    private statusEl: HTMLElement;
    private currentPageEl: HTMLElement;
    private totalPagesEl: HTMLElement;
    private zoomDisplayEl: HTMLElement;
    private buildInfoEl: HTMLElement;

    constructor() {
        // Get DOM elements
        this.container = document.getElementById('pdf-container')!;
        this.loadingOverlay = document.getElementById('loading-overlay')!;
        this.errorOverlay = document.getElementById('error-overlay')!;
        this.statusEl = document.getElementById('connection-status')!;
        this.currentPageEl = document.getElementById('current-page')!;
        this.totalPagesEl = document.getElementById('total-pages')!;
        this.zoomDisplayEl = document.getElementById('zoom-display')!;
        this.buildInfoEl = document.getElementById('build-info')!;

        // Configure PDF.js
        pdfjsLib.GlobalWorkerOptions.workerSrc =
            'https://cdnjs.cloudflare.com/ajax/libs/pdf.js/3.11.174/pdf.worker.min.js';

        this.setupEventListeners();
        this.connectWebSocket();
        this.loadPdf();
    }

    private setupEventListeners(): void {
        // Toolbar buttons
        document.getElementById('btn-prev')?.addEventListener('click', () => this.prevPage());
        document.getElementById('btn-next')?.addEventListener('click', () => this.nextPage());
        document.getElementById('btn-zoom-in')?.addEventListener('click', () => this.zoomIn());
        document.getElementById('btn-zoom-out')?.addEventListener('click', () => this.zoomOut());
        document.getElementById('btn-fit-width')?.addEventListener('click', () => this.fitWidth());
        document.getElementById('btn-fit-page')?.addEventListener('click', () => this.fitPage());
        document.getElementById('btn-download')?.addEventListener('click', () => this.download());
        document.getElementById('btn-retry')?.addEventListener('click', () => this.loadPdf());

        // Keyboard shortcuts
        document.addEventListener('keydown', (e) => this.handleKeyboard(e));

        // Scroll tracking
        document.querySelector('main')?.addEventListener('scroll', () => this.updateCurrentPage());

        // Shortcuts modal
        document.getElementById('btn-close-shortcuts')?.addEventListener('click', () => {
            document.getElementById('shortcuts-modal')!.style.display = 'none';
        });
    }

    private connectWebSocket(): void {
        const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
        this.ws = new WebSocket(`${protocol}//${window.location.host}/ws`);

        this.ws.onopen = () => {
            this.setStatus('connected');
            this.buildInfoEl.textContent = 'Connected';
        };

        this.ws.onmessage = (event) => {
            this.handleWsMessage(event.data);
        };

        this.ws.onclose = () => {
            this.setStatus('disconnected');
            this.buildInfoEl.textContent = 'Disconnected - Reconnecting...';
            // Reconnect after delay
            setTimeout(() => this.connectWebSocket(), 2000);
        };

        this.ws.onerror = () => {
            this.setStatus('disconnected');
            this.buildInfoEl.textContent = 'Connection error';
        };
    }

    private handleWsMessage(data: string): void {
        if (data === 'reload') {
            this.setStatus('building');
            this.buildInfoEl.textContent = 'Rebuilding...';
            // Save scroll position
            this.scrollPosition = document.querySelector('main')?.scrollTop || 0;
            this.loadPdf();
        } else {
            try {
                const msg = JSON.parse(data);
                switch (msg.type) {
                    case 'BuildStart':
                        this.setStatus('building');
                        this.buildInfoEl.textContent = 'Building...';
                        break;
                    case 'BuildComplete':
                        this.buildInfoEl.textContent = `Built in ${msg.data.duration_ms}ms`;
                        break;
                    case 'Error':
                        this.showError(msg.data.message);
                        break;
                }
            } catch {
                // Simple text message
            }
        }
    }

    private setStatus(status: 'connected' | 'disconnected' | 'building'): void {
        this.statusEl.className = `status ${status}`;
        const textEl = this.statusEl.querySelector('.status-text');
        if (textEl) {
            switch (status) {
                case 'connected':
                    textEl.textContent = 'Connected';
                    break;
                case 'disconnected':
                    textEl.textContent = 'Disconnected';
                    break;
                case 'building':
                    textEl.textContent = 'Building...';
                    break;
            }
        }
    }

    async loadPdf(): Promise<void> {
        if (this.isLoading) return;
        this.isLoading = true;

        this.loadingOverlay.style.display = 'flex';
        this.errorOverlay.style.display = 'none';

        try {
            // Add cache-busting parameter
            const url = `/pdf?t=${Date.now()}`;
            const loadingTask = pdfjsLib.getDocument(url);
            this.pdfDoc = await loadingTask.promise;

            this.totalPagesEl.textContent = String(this.pdfDoc!.numPages);
            this.currentPageEl.textContent = String(this.currentPage);

            await this.renderAllPages();

            this.setStatus('connected');
            this.buildInfoEl.textContent = 'Ready';

            // Restore scroll position
            setTimeout(() => {
                const main = document.querySelector('main');
                if (main) main.scrollTop = this.scrollPosition;
            }, 100);

        } catch (error: any) {
            console.error('Error loading PDF:', error);
            this.showError(error.message || 'Failed to load PDF');
        } finally {
            this.isLoading = false;
            this.loadingOverlay.style.display = 'none';
        }
    }

    private showError(message: string): void {
        document.getElementById('error-message')!.textContent = message;
        this.errorOverlay.style.display = 'flex';
        this.setStatus('connected');
    }

    async renderAllPages(): Promise<void> {
        if (!this.pdfDoc) return;

        this.container.innerHTML = '';

        for (let pageNum = 1; pageNum <= this.pdfDoc.numPages; pageNum++) {
            const page = await this.pdfDoc.getPage(pageNum);
            const viewport = page.getViewport({ scale: this.scale });

            const wrapper = document.createElement('div');
            wrapper.className = 'page-wrapper';
            wrapper.dataset.page = String(pageNum);

            const canvas = document.createElement('canvas');
            const context = canvas.getContext('2d')!;

            canvas.width = viewport.width;
            canvas.height = viewport.height;

            wrapper.appendChild(canvas);

            const pageNumber = document.createElement('div');
            pageNumber.className = 'page-number';
            pageNumber.textContent = String(pageNum);
            wrapper.appendChild(pageNumber);

            this.container.appendChild(wrapper);

            await page.render({
                canvasContext: context,
                viewport: viewport
            }).promise;
        }

        this.updateZoomDisplay();
    }

    private updateZoomDisplay(): void {
        this.zoomDisplayEl.textContent = `${Math.round(this.scale * 100)}%`;
    }

    private updateCurrentPage(): void {
        const pages = this.container.querySelectorAll('.page-wrapper');
        const mainRect = document.querySelector('main')!.getBoundingClientRect();

        for (const page of pages) {
            const rect = (page as HTMLElement).getBoundingClientRect();
            if (rect.top <= mainRect.top + 100 && rect.bottom > mainRect.top + 100) {
                this.currentPage = parseInt((page as HTMLElement).dataset.page || '1');
                this.currentPageEl.textContent = String(this.currentPage);
                break;
            }
        }
    }

    // Navigation
    prevPage(): void {
        if (this.currentPage > 1) {
            this.currentPage--;
            this.scrollToPage(this.currentPage);
        }
    }

    nextPage(): void {
        if (this.pdfDoc && this.currentPage < this.pdfDoc.numPages) {
            this.currentPage++;
            this.scrollToPage(this.currentPage);
        }
    }

    private scrollToPage(pageNum: number): void {
        const pageEl = this.container.querySelector(`[data-page="${pageNum}"]`);
        if (pageEl) {
            pageEl.scrollIntoView({ behavior: 'smooth', block: 'start' });
            this.currentPageEl.textContent = String(pageNum);
        }
    }

    // Zoom
    zoomIn(): void {
        this.scale = Math.min(this.scale * 1.25, 5);
        this.renderAllPages();
    }

    zoomOut(): void {
        this.scale = Math.max(this.scale / 1.25, 0.25);
        this.renderAllPages();
    }

    fitWidth(): void {
        if (!this.pdfDoc) return;

        this.pdfDoc.getPage(1).then((page: PDFPage) => {
            const viewport = page.getViewport({ scale: 1 });
            const containerWidth = document.querySelector('main')!.clientWidth - 60;
            this.scale = containerWidth / viewport.width;
            this.renderAllPages();
        });
    }

    fitPage(): void {
        if (!this.pdfDoc) return;

        this.pdfDoc.getPage(1).then((page: PDFPage) => {
            const viewport = page.getViewport({ scale: 1 });
            const main = document.querySelector('main')!;
            const containerWidth = main.clientWidth - 60;
            const containerHeight = main.clientHeight - 60;

            const scaleX = containerWidth / viewport.width;
            const scaleY = containerHeight / viewport.height;
            this.scale = Math.min(scaleX, scaleY);

            this.renderAllPages();
        });
    }

    // Download
    download(): void {
        window.open('/pdf', '_blank');
    }

    // Keyboard handling
    private handleKeyboard(e: KeyboardEvent): void {
        // Don't handle if in input field
        if ((e.target as HTMLElement).tagName === 'INPUT') return;

        switch (e.key) {
            case 'ArrowLeft':
            case 'PageUp':
                e.preventDefault();
                this.prevPage();
                break;
            case 'ArrowRight':
            case 'PageDown':
            case ' ':
                e.preventDefault();
                this.nextPage();
                break;
            case '+':
            case '=':
                e.preventDefault();
                this.zoomIn();
                break;
            case '-':
                e.preventDefault();
                this.zoomOut();
                break;
            case 'w':
            case 'W':
                e.preventDefault();
                this.fitWidth();
                break;
            case 'f':
            case 'F':
                e.preventDefault();
                this.fitPage();
                break;
            case 'Home':
                e.preventDefault();
                this.currentPage = 1;
                this.scrollToPage(1);
                break;
            case 'End':
                e.preventDefault();
                if (this.pdfDoc) {
                    this.currentPage = this.pdfDoc.numPages;
                    this.scrollToPage(this.pdfDoc.numPages);
                }
                break;
            case '?':
                document.getElementById('shortcuts-modal')!.style.display = 'flex';
                break;
            case 'Escape':
                document.getElementById('shortcuts-modal')!.style.display = 'none';
                break;
        }
    }
}

// Initialize on load
document.addEventListener('DOMContentLoaded', () => {
    new PDFPreview();
});
