% Made by r/tools/generate.py. Do not edit.
\name{prandtl_meyer_mach}
\alias{prandtl_meyer_mach}
\alias{prandtl_meyer_mach_f32}
\title{prandtl meyer mach}
\description{Tells you the Mach number that goes with a given Prandtl-Meyer angle.}
\usage{
prandtl_meyer_mach(gamma, nu)
prandtl_meyer_mach_f32(gamma, nu)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{nu}{(radian): the Prandtl-Meyer angle. It is finite, at least 0 and below the limit angle.}
}
\value{The Mach number (no unit), at least 1.}
