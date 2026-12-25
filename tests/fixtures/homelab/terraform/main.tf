terraform {
  required_providers {
    cf = {
      source  = "cloudflare/cloudflare"
      version = "~> 5.0"
    }
    hcloud = {
      source = "hetznercloud/hcloud"
    }
  }
}

provider "cf" {}
provider "random" {}
# provider "aws" {}

module "dns" {
  source = "./modules/dns"
}

module "network" {
  source  = "terraform-hcloud-modules/network/hcloud"
  version = "1.0.0"
}
