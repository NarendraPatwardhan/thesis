import os

from dotenv import load_dotenv

# Load environment variables from .env file
load_dotenv()

# Access the variable
api_key = os.getenv("GEMINI_KEY")

import logging
import time
from collections import deque
from typing import Optional

import torch
import uvicorn
from fastapi import FastAPI, HTTPException
from google import genai
from google.genai import types
from pydantic import BaseModel
from transformers import AutoModelForCausalLM, AutoTokenizer

# Gemini model mapping
GEMINI_MODELS = {
    "pro": "gemini-2.5-pro",
    "flash": "gemini-2.5-flash",
}

# Model rate limits
MODEL_LIMITS = {
    "pro": {"rpm": 2, "rpd": 100},
    "flash": {"rpm": 10, "rpd": 250},
}


class LLMInterface:
    """
    Unified interface for local (standard + 'thinking') and Gemini models.
    """

    def __init__(self, local_model_id="unsloth/Qwen3-0.6B"):
        self.local_model_id = local_model_id
        self.device = "cuda" if torch.cuda.is_available() else "cpu"
        logging.info(
            f"Initializing local model '{local_model_id}' on device {self.device}..."
        )
        self.tokenizer = AutoTokenizer.from_pretrained(local_model_id)
        self.model = AutoModelForCausalLM.from_pretrained(local_model_id).to(
            self.device
        )
        logging.info("Local model initialized successfully.")

        # Gemini client
        self.gemini_client = genai.Client(api_key=api_key)

        # Track request timestamps for rate limiting (Gemini only)
        self.request_times = {k: deque() for k in MODEL_LIMITS.keys()}

    def _check_rate_limit(self, kind: str):
        if kind not in MODEL_LIMITS:  # local models are exempt
            return

        limits = MODEL_LIMITS[kind]
        now = time.time()

        while self.request_times[kind] and now - self.request_times[kind][0] > 86400:
            self.request_times[kind].popleft()

        if len(self.request_times[kind]) >= limits["rpd"]:
            wait_time = 86400 - (now - self.request_times[kind][0])
            logging.warning(
                f"{kind} model RPD limit reached. Waiting {wait_time:.1f}s..."
            )
            time.sleep(wait_time)

        last_requests = [t for t in self.request_times[kind] if now - t < 60]
        if len(last_requests) >= limits["rpm"]:
            wait_time = 60 - (now - last_requests[0])
            logging.warning(
                f"{kind} model RPM limit reached. Waiting {wait_time:.1f}s..."
            )
            time.sleep(wait_time)

        self.request_times[kind].append(time.time())

    def _generate_local(
        self, prompt: str, system_prompt: str | None, enable_thinking: bool
    ) -> str:
        messages = [{"role": "user", "content": prompt}]
        if system_prompt:
            messages.insert(0, {"role": "system", "content": system_prompt})

        text = self.tokenizer.apply_chat_template(
            messages,
            tokenize=False,
            add_generation_prompt=True,
            enable_thinking=enable_thinking,
        )
        model_inputs = self.tokenizer([text], return_tensors="pt").to(self.device)

        generated_ids = self.model.generate(
            model_inputs.input_ids,
            max_new_tokens=2048,
            do_sample=True,
            temperature=0.7,
            top_p=0.9,
            pad_token_id=self.tokenizer.eos_token_id,
        )
        output = self.tokenizer.decode(
            generated_ids[0][model_inputs.input_ids.shape[1] :],
            skip_special_tokens=True,
        )
        return output.strip()

    def _generate_gemini(
        self, prompt: str, system_prompt: str | None, kind: str, contents=None
    ) -> str:
        config = (
            types.GenerateContentConfig(system_instruction=system_prompt)
            if system_prompt
            else None
        )
        response = self.gemini_client.models.generate_content(
            model=GEMINI_MODELS[kind], config=config, contents=contents or prompt
        )
        return response.text.strip()

    def generate(
        self, prompt: str, system_prompt: str | None = None, kind: str = "local"
    ) -> str:
        self._check_rate_limit(kind)

        match kind:
            case "local":
                return self._generate_local(
                    prompt, system_prompt, enable_thinking=False
                )
            case "local*":
                return self._generate_local(prompt, system_prompt, enable_thinking=True)
            case "pro" | "flash":
                return self._generate_gemini(prompt, system_prompt, kind)
            case _:
                raise ValueError(f"Unknown model kind: {kind}")


# FastAPI application
app = FastAPI(
    title="LLM Interface API", description="API wrapper for the LLMInterface class"
)

# Global instance of the LLM interface
llm_interface = LLMInterface()


class GenerateRequest(BaseModel):
    prompt: str
    system_prompt: Optional[str] = None
    kind: str = "local"


class GenerateResponse(BaseModel):
    response: str


@app.post("/generate", response_model=GenerateResponse)
async def generate_text(request: GenerateRequest):
    """
    Generate text using the specified model kind.

    - kind options: "local", "local*", "pro", "flash"
    """
    try:
        generated = llm_interface.generate(
            prompt=request.prompt,
            system_prompt=request.system_prompt,
            kind=request.kind,
        )
        return GenerateResponse(response=generated)
    except ValueError as e:
        raise HTTPException(status_code=400, detail=str(e))
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Generation failed: {str(e)}")


@app.get("/health")
async def health_check():
    return {"status": "healthy"}


if __name__ == "__main__":
    uvicorn.run(app, host="0.0.0.0", port=8000)
